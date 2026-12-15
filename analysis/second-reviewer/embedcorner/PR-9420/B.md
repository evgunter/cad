# Review r2 of PR #9420 (`embedcorner/curved-far-corner`), frozen head `a3a3ae1a9b`

## Verdict: APPROVE-WITH-FIXES

I found no unsound admission. Every adversarial body I built is refused at the head, and the controls read. The fixes are all pins and text:
- one guard the PR calls redundant is not;
- one guard is pinned only by a slow-set fuzzer;
- several statements in the PR body, the two rows and two test docs say things the probes contradict.

No MAJOR.

**How I probed.** One probe branch off the frozen head carried runtime knobs in `injective.rs` (each knob removes one check) and report rows that print what each fixture reads under each knob. All fixtures are on the PR's own `short_arc` plane fixture unless stated. The `Interval`-surface unit fixture is the only scalar I exercised below the body level.

## Findings

### 1. MINOR — "MF10 and MF13 cover each other" is false; `apart` on the far reading is a live guard with no pin
- **Where:** `crates/topo/src/injective.rs:15534` (`apart` in `clear`), and the PR body's "MF10 and MF13 (redundant pair, defence)".
- **Fixture (`S_ret60`):** unit-circle arc from 0° to 60°, `O` from (0.5, 0) to `V`, `O′` from `V′` horizontally to (−1.5, sin 60°), cell `(−0.5, 1.002) × (−0.003, 0.9659)`. The continuation past `V′` leaves the columns at the top and comes back into `R` as a second run (105° to 120°).
- **Result:**
  - head: `Local`, refused at `clear`;
  - `apart` skipped for far readings (MF10): `Of((−0.5, 1.002), (−0.003, 0.9659))`, with MF13 still on;
  - MF13 dropped alone: `Local`.
- **Control:** the same body in a cell that does not reach the returning run, `(0.2, 1.002) × …`, reads `Of` at the head. So the head's refusal is `apart`'s.
- **Why the PR's argument misses it:** it covers only `V′` lying on another run. It does not cover a third run that holds neither end, which the two-sided continuation makes possible.
- **Limit of the demonstration:** I showed that the presentation is produced with two runs in `R`. I did not show a wrong pair certificate. `graph_read`'s own comment (line 15466) calls `apart` "the load-bearing guard" for that premise.
- **Direction that does hold:** MF13 is covered by `apart`, BY INSPECTION and consistent with the knob runs.
- **Fix:** add the row, and correct the body's claim.
- DEMONSTRATED, run 49652353973.

### 2. MINOR — MF2's refusal is reached, and it is redundant, not "the one unpinned soundness guard"
- **Where:** `injective.rs:15845` (`run.is_some() ||`).
- **The claim contradicted:** the PR body and the residue row say "No row reaches a corner where `O` is a run with `E` and `V′` is in the cell".
- **It is reached by:**
  - the PR's own unit row's reflex case, read from `V′` as the near corner;
  - the needle row at 10°, 3° and 1°, on planes;
  - my `S_run` (`O` from (1.5, −0.2) to `V`, reflex and advancing), where the far edge also reads `Face`, exactly the guarded state.
- **With the check dropped,** `S_run` and the reflex case are still `Local`.
- **Why (BY INSPECTION):** the run arm re-clears with `clear(.., None, None)` at 15850. `O′` is in reach of `R` whenever `V′` is, and it is not admitted there. It becomes a wall beside that does not end at `V`, and `!rest.is_empty()` at 15897 refuses.
- **Consequences for the text:**
  - the unit row's doc line "Red if the far end is read where `O` is not read alone" (about `injective.rs:40290`) is false;
  - the residue row's prescription ("a row where `O` reads as a run and `O′` leaves `V′` … would also pin this refusal") is wrong: `S_run` is that row and does not pin it.
- **I could not build a case where MF2 admits a wrong corner.** The only escape is `O′` also ending at `V` (three face edges at `V`).
- DEMONSTRATED for reachability and redundancy, runs 49652353973 and 49652682628.

### 3. MINOR — the far end's `leaves_curve` check is pinned only in the slow set
- **Where:** `injective.rs:15832`.
- **Mutant:** a curved `O′` at the far end is always read `Face`.
  - default set: all 657 `topo` `injective::` rows green (run 49652398142);
  - slow set: 661 of 662 green; only the random-seed fuzzer `corners_of_two_conics_are_read_as_their_loops_at_random` is red ("2 presentations misread their face", run 49654724413).
- **The unit row has only straight `O′`.**
- **Two deterministic fixtures that are `Local` at the head and `Of` under the mutant:**
  - `S_curl`: `O′` an arc of radius 0.0049 leaving `V′` 10° inside the tangent, curling clockwise out through the continued circle inside `R`; cell `(0.9990, 1.0003) × (−0.001, 0.0225)`.
  - `S_reflex_curved`: `O′` an arc of radius 0.3 leaving `V′` outward.
- **Control:** a benign curved `O′` (radius 0.3, bending inward) reads `Of`.
- DEMONSTRATED, run 49652353973.

### 4. MINOR — the needle row and the closed row overstate "both faces"
- **Where:**
  - `crates/sweep/tests/band_turn_overrun_fillet.rs:1264-1272`: "read on both faces from both ends of the arc … Red if either face of that pair reads the arc from one end alone";
  - the closed row's "takes the first fix above, on both faces";
  - the PR body's reading section.
- **What the probes show on the needle, at all three angles:**
  - the far reading never succeeds on a plane (`far_ok_plane=0`);
  - with `far_through` off on planes only, all three angles are `Embedded`;
  - with it off on periodic charts only, 1° refuses `Uncertified{4v3, 7v1, 3v3, Departure}`.
- **So the witness is closed by the cylinder alone** (`far_read` plus the far reading from `18v5`). The plane is read by readings that already existed.
- **The oblique cut is the same:** its whole gain (cornered 12 to 6, certified 18 to 12) is on periodic charts.
- **Net pin coverage:**
  - the far reading succeeding on a plane is pinned by the unit row only, by no body;
  - the far reading on a periodic chart (wrap, `nearest`, copies, `no_other_copy`) has positive body rows only and no refusal row.
- DEMONSTRATED, runs 49652682628 and 49654413014.

### 5. MINOR — the unit row's "O′ shared" line promises a red the lane's own MF11 says does not happen
- **Where:** `injective.rs` unit row doc, "Red if [`far_through`] reads a shared `O′`", against MF11 (none red) in the PR body.
- Same shape as the MF2 doc line in finding 2.
- BY INSPECTION of the body's mutant table. I did not rerun MF11.

### 6. NOTE — soundness probes, all refused at the head
All DEMONSTRATED in run 49649827981 or 49652353973.

| body | head reads |
|---|---|
| `O′` tangent along the continuation, outside the disc | `Local` |
| `O′` a chord 1e-3, 1e-5 or 1e-7 rad inside the tangent, re-crossing the continued circle inside `R` | `Local` |
| the same chord at 4e-3 rad, re-crossing outside the columns | `Of` (correct) |
| a wall wholly across the arc beside its middle | `Local` |
| a short `O′` whose next edge crosses out through the continuation | `Local` |
| the same with the next edge staying inside | `Of` |

BY INSPECTION:
- `V′ = V`, a closed `O′`, `O′ = O` and a shared `O′` are filtered in `far_through`. The arguments for MF11, MF12 and MF14 hold.
- On a periodic chart, a `V′` wrapped to the wrong copy is refused: `no_other_copy` and `walk_from_vertex`'s copy scan see `O′`'s true copy in `R`.
- No path returns `Ok` with a far end unread: the fold-back, notch, conic and lens returns are all excluded by `far_through`.

Not probed: nearly straight curves, non-conic forms (a helix, a spline row with a form), and anything on a torus, cone or sphere.

### 7. NOTE — `far_read` changes only the refusal type
- **Where:** `injective.rs:8830`, used at 9016.
- `unread_corners` feeds `Structural` typing only, so no corner can slip into a reading through it; each reading keeps its own checks. BY INSPECTION.
- Its effect is the one stated: without it the needle at 1° is red (the lane's 49629540766, which I read).
- **Cost, not soundness:** it does not depend on the cell. A corner at the end of a long `E` that no cell reads alone is now `Local` at every depth instead of `Structural`, so the walk splits to the depth floor there. The doc admits the case. No row measures it.

### 8. NOTE — the re-pinned floor is a real improvement
Oblique cut, on both scalars (DEMONSTRATED, run 49649827981):

| | holds | cornered | certified | splits | per-pair counts |
|---|---|---|---|---|---|
| far reading off (main's behaviour) | yes | 12 | 18 | 18 | [2, 2, 5, 4, 5] |
| head | yes | 6 | 12 | 12 | [2, 2, 2, 4, 2] |

Every pair is still examined and nothing is refused. `>= 6` is the exact count observed.

### 9. NOTE — the needle row runs the new path at each angle, but needs it only at 1°
- The far check is reached at 10°, 3° and 1°. With `far_through` and `far_read` off, 10° and 3° are still `Embedded`, as the PR body says.
- The far end is read at first order every time on periodic charts. Withholding the order-two reading there changes nothing.
- So the comment added at `injective.rs:12692-12698` ("at a curve's far end … any chart may reach it") describes a path no row reaches on a periodic chart.
- DEMONSTRATED, run 49654413014.

### 10. NOTE — the rest checks out
- **Census:** the diff adds no `.lo()`/`.hi()` read; one existing read is re-flowed. Confirmed by grep of the diff.
- **Docs:** `docs/DESIGN.md` and `crates/topo/README.md` are untouched and nothing in them is changed by implication.
- **Tracker:** `work.py lint` is ok.
- **Foreign comments:** PR 9420 has no comments or reviews.

## Style
Questions exercised: Q1 (prose and constants greps over the diff), Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in part: I read the touched functions and their neighbours in `injective.rs`, not the 63k-line file end to end.

- **S1 (Q1, likely)** — `injective.rs:8830` `far_read` against `:9273` `far_through`. One predicate is spelled twice from the two ends: exactly one other edge at the far vertex, `O′` open, `O′` not shared, `O′ ≠ O`, a form past the span, `OnShared::Read`. No sentence says they must agree. `far_read` has no `ext > 0` test and reaches "read alone" through `reading_in`, where `far_through` uses the `Through` flags. This is the drift shape.
- **S2 (Q1, likely)** — `FarEnd`/`far_through` (curve) against `FarCorner`/`far_corner`/`corner_reach` (line, PR 8126). Two near-parallel structures for "the read edge's far end and the one other face edge there". The line side has one helper holding its admission list; the curve side spells its admission inline in `graph_read` (`far_o`, `clear`'s `also`). I would look at `present_wall`/`present_walls` next, where the residue row predicts a third copy.
- **S3 (Q1/Q7, likely)** — `injective.rs:15817-15844`. The far end's straight-or-curved dispatch duplicates the near end's at 15660-15751, with a hand-built `far_th` (`..*th`, `..th.corner`) that carries the near corner's `on`, `read`, `span`, `conic` and so on across. It is correct today only because `far_through` pre-filters. Nothing ties the two.
- **S4 (Q1, sure)** — `injective.rs:9304` `(TURN − (t1 − t0)) * 0.25` beside `:9224` `(t1 − t0).min((TURN − (t1 − t0)) * 0.5)`. Two extension rules sit forty lines apart. The far one drops the "as much again" cap, so a 6e-6 arc is continued about 90° each way. That is what makes the third run of finding 1 possible. No mutant varies the quarter.
- **S5 (Q2/Q5, sure)** — the unit row's doc has two "Red if" lines that the lane's own mutants (MF2, MF11) show are not red (findings 2 and 5). The needle row's "either face" line is the same shape (finding 4). This is a class: every "Red if" in the two new rows should be checked against the mutant table.
- **S6 (Q2, likely)** — `far_through`'s doc gives "`O′` not shared (the curve's zero would not name it)" as a premise. The PR body calls the same check defence, with a different reason. `run.is_some()` likewise reads as a soundness premise in the doc and is redundant in fact.
- **S7 (Q3, likely)** — `band_turn_overrun_fillet.rs:1292`. At any band other than 1e-9, each of the three bodies may stand down, and no floor counts the bodies asked. The row can be green having asserted nothing. The PR body's "probe … at ε = 1e-12 is green" does not say how many built.
- **S8 (Q3, unsure)** — the unit row's "arc all but 0.02 of a turn" case names no mutant that reds it. I did not test whether the `ext <= 0` guard or the quarter is what refuses it.
- **S9 (Q4, likely)** — `injective.rs:12692-12698`. The comment once recorded that only a plane's chart reaches `leaves_curve`'s order-two lever. It now asserts the lever holds on any chart at a far end, with no row there (finding 9). I think the code is right and the sentence unproven, not that the code drifted.
- **S10 (Q6, sure)** — MF2 is disclosed as owed "with that run's far reading". The schedule is the P3 residue row, whose prescription finding 2 shows would not pin it. It is scheduled, but to the wrong test.
- **S11 (Q6, unsure)** — `.config/nextest.toml`'s "18.8 s local dev" is a measurement with no guard. It follows the file's existing convention.
- **S12 (Q7, unsure)** — `present_curved_as` now wraps its whole body in a `read` closure and computes `far_through` even when the first reading is `Ok`. Every `Local` corner refusal now pays a second full reading over an `R` widened to a possibly distant `V′`. The cost is unmeasured in the PR.

## Run ids
- **Mine:**
  - 49649827981 — `topo` and `sweep` report rows;
  - 49652353973 — `topo` report with stage flags and the return-run fixtures;
  - 49652682628 — needle, far reading off by chart kind;
  - 49654413014 — needle and oblique cut, first-order-only and by chart kind;
  - 49652398142 — curved-far mutant, default set, green;
  - 49654724413 — the same mutant, slow set, one red.
- **The lane's, read only:** 49629540766 (log read), 49630877458 and 49629494127 (conclusions only).

## Housekeeping
- The three probe branches (`embedcorner/review-9420-r2-knobs`, `-curved16`, `-needle`) are deleted, and the workspace is removed with `clean-lanes.sh`.
- Nothing was posted to the PR.

## Usage
About 2 h 10 min wall time. Token count is not known to me. Nothing was built locally.