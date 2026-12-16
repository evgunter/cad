**Fix pass 3: near-run (PR 8408), from both delta-2 reports combined.** Both reviewers read `e921a69dc6` and report APPROVE-WITH-FIXES with no MAJOR. Letter A holds on everything they built: no count, chart, depth, order or ε moved a verdict, and nothing they built or mutated clears a face that should refuse. What is left is rows, text and one test harness. This pass is small. Do it on top of your merge of main.

- **Standing discipline:** `docs/prompts/implementer-discipline.md`.
- **Order:**
  1. Push your merge of main (`df018f986d` or its successor) as soon as its gates pass, so the hosted run starts and the reviewers can read the merge. Report its conflict resolutions and the two rows' three verdicts, as asked.
  2. Then do this pass on top of it and push once more.
- **Gates:** as before: `scripts/gates/` whole (incl. `payload-rung-sweep.py --check`), rustfmt, `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`, the doc gate, `work.py lint`, the census (`--run-ignored all --ignore-default-filter`), `scripts/check-fast-set-times.py`'s bars, `scripts/check-slow-set-names.py`.

The reviewers' probes are on `embed/near-run-review-e262c5-delta2` (R1, `fcdc59079d`) and `embed/near-run-review-d26f49-delta2` (R2, `8a40cb1127`). You may take rows from them, renamed, but none of their mutant switches.

## TAKEN

### 1. The within-band row names the face (R1 m3, R2 m3; bilateral)

`a_face_wholly_within_the_band_of_the_other_refuses_naming_it` asserts `StrangerPart::Face(_)` and `length.1 ≤ band`. Its fixture gives both faces `FaceKey::default()`, so the row cannot tell which face it named. Give the two faces distinct keys. Then assert the face named, and `of`. Report M12 red on it again.

Both reviewers asked where your M12 sits. R1's M12 takes a part read in the band as clear in `ask`, and is red on nine rows. Yours takes `Whole::WithinBand` as `Found` in the wholeness search. Name the site of each in the body.

### 2. The hold, pinned in both directions, and no print-only skips (R2 m5, R1 m6; bilateral class)

- `a_proved_crossing_outranks_a_refusal_the_asks_hold` stands down below ε 1e-10 with a `println!` "SKIPPED" and asserts nothing there. That is the class letter G removed. Assert what the row reads below 1e-10, or move that ε out of the row with the reason.
- The hold is pinned one way only: a crossing outranks a held refusal. Pin the other way too: under the `#[cfg(test)]` stand-in, **a body the walk would certify stays refused**, never `Embedded`. R2 showed this direction last round with `force_undecided`. Report `budget_not_held`, or the mutant that drops the hold on that side, red on the new row.
- `cap_rows::cap_scan_causes` is an `#[ignore]`d probe that asserts nothing. Remove it, or make it assert what it prints.

### 3. The cap scan's catch covers the build only (R2 m2)

`cap_rows::asks_if_built` wraps the asks in `catch_unwind`. A panic inside an ask (a kernel defect, or `station_region`'s `unreachable!`) would print "not built" and the row would stay green. Narrow the catch to the fixture build. A panic in an ask must fail the row.

At 1e-6 the near-pole chart's 20 panics are all at `test_support_fixtures.rs:466` (a pcurve `MapResidual` certify). That is the fixture's limit. Keep reporting it as unbuilt.

### 4. What keeps the count from deciding, said in the doc (R1 m1, R2 m4, R2 style; the reviewers differ)

The reviewers' mutants disagree, because they are different mutations:
- **R1:** your M16 (the on-face key dropped) survives every row, the slow scan at /4 included. R1's "foot bound without its Inside check" and "foot bound read from below" are red. R1 concludes the bound does the work and the key saves cells.
- **R2:** its `key_dropped` orders on-face cells as off-face ones. It is red on the fast cap row: the pole cap at 1.1 bands refuses `WitnessCells 4096`. R2 concludes the key is not cost-only.

Do this:
- Run both mutations on the head and say exactly what each changes.
- Then make `a_point_clear_of`'s doc say what each part does and which one keeps a count from deciding, as the mutants show it. The doc should not credit the order alone if the bound carries the rule, or the bound alone if the order does.
- Add a row on cells read before the witness, so the weaker of the two is red too. The scan's own figure will do: the most cells any clearing cap reads, with a stated margin under `WITNESS_CELLS` / 4. R1 measured up to 823 on its fresh charts at 1e-9, and R2 146–305 on its own. Take the bar from the worst chart either reviewer built.

### 5. "1.1", not "1.02" (R2 m1)

On R2's fresh charts, caps 1.01 and 1.02 bands deep refuse `WitnessCells`, identically at /4, ×1 and ×16:
- ε 1e-9: fresh3, fresh7, fresh11, fresh16;
- ε 1e-12: fresh15;
- ε 1e-6: fresh6, also at 1.05.

That is a refusal at the band's scale, which letter A's bar allows. Your row asserts from 1.1 and is true. Correct every text that says "every cap 1.02 bands deep or deeper clears": the body, any doc, any row comment. Report the 1.01–1.05 table with those charts.

### 6. The fold row's name (R1 m4, R2 m6; bilateral)

`the_carvetail_fold_is_refused_at_its_seam_or_the_pair_budget_and_never_holds` now also accepts `Sliver{near}` with `length.1 < ε`, before the walk. Both reviewers judge that sound: the walk's `Crosses` still outranks a held refusal, and the arm never admits `Embedded`. Rename the row so its name lists what it accepts.

### 7. Test scaffolding out of the search (R1 style, R2 style Q7; bilateral)

`a_point_clear_of` carries about fifteen `#[cfg(test)]` blocks and two macro pairs, interleaved through the production search. They are test-only, but a reader has to skip them to follow it. Gather them into one hook, such as a counter the search reports to, so the search reads straight. If that costs a production branch or allocation, say so and keep the smaller of the two.

### 8. Small items

- **`low_end` and `high_end`** (R1 m5, and letter F asked it): still `pub` and re-exported, with no reader outside `geom`. Make them crate-private, or name the outside reader.
- **`off_level` / `off_flat`** (R2 style): the comment's "reading them as none spends the turned bracket's cuts" is a cost argument beside the soundness reason. Mark it as cost, or drop it.
- **The exhausted case's naming** (R1, R2 on claim 4): the DESIGN clause mandates the refusal. That it is a `Sliver` naming the face is your shape, not the clause's words. Say so where the doc cites the clause.
- **A spline other face** (R1 m2, by inspection): the key and the foot bound both need a closed-form carrier. Against a spline face, `carrier_floor` is 0 and `stands_within` unbounded, so the order falls back to widest-first. File it as a work row (P2, `--program embed`), unless you can build the fixture cheaply. If you can, make it a row and report what it reads.

### 9. The PR body

The body still describes `ec90ea2147`. Rewrite it for the head you push, in the form of the last one. PATCH it, keeping my footer: the session link in the footer must be mine. Include the re-run tables (J), the mutant table with the site of each mutant, and the merge's conflict resolutions.

## NOT TAKEN

- **R2's M7 row** (a planar part whose placement station lands in the band of the trim). It is already filed P2, and the arm can only lower a low end, so it can only refuse more.
- **M5, M14, M18**: both reviewers judge them equivalent or cost-only on what they built. Nothing is owed beyond the body's survivor list.

## Report

- Two pushes: the merge as soon as its gates pass, then this pass once every item is done and the gates pass.
- After each push, report the head. With the second report, give per item what changed with `file:line`, each mutant's result on the head named, and each gate's result.
- The same two reviewers read the merge and this pass as one addendum.
