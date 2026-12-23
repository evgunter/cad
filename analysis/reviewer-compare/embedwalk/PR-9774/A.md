# Review A of PR #9774

Frozen head `e930e30463cc7ade5289908c6b6da0a5ec68fafb`, merge base `4dee0a21d8`.

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The gate change is sound by inspection, and the "now not asked" direction is demonstrated empty on the test corpus that ran. The fixes are one missing pin (finding 1) and one stale tracker sentence (finding 2).

## Answers to the six claims

1. **Soundness of the wider gate: holds, BY INSPECTION (`likely`).** Nothing in the reading leans on a point lift.
   - `injective::one_sphere_meets_on_shared` (`crates/topo/src/injective.rs:5568`) takes only chart marks, two chart rectangles and the `off` door.
   - `sphere_frontier` (`injective.rs:5489`) reads only `Boundary`.
   - `LocalMemo::frontier` (`clearance.rs:4309`) reads only the kind and the boundary.
   - The door is `station_region(w.body, w.face, …)` (`clearance.rs:5572`), which reads the body and the face, not the window's lifted carrier.
   - The old certification check is made elsewhere, as the body says: `window_of` refuses through `carrier_lifted` / `certified_lift` (`clearance.rs:5772`, `6079`).
   - The old "finite point" check is not needed by any step of the reader.
2. **The identity test: sound, BY INSPECTION (`likely`).**
   - `Window` is built in one place (`clearance.rs:5942`), with `record: f.record().surface` from the same face view as the lifted carrier.
   - Both windows hold `&'b Body`, so the body cannot change while both live; `Body` has no interior mutability on its surfaces.
   - Sense does not move the chart; capped cells return before the gate; `Which` only labels a side.
   - `core::ptr::eq` is a tightening over the caller-asserted `same_body` flag. The three callers that pass `true` (`clearance.rs:8835`, `editor-core/src/clearance.rs:1720`, `editor-core/src/eval/wire.rs:3556`) read both sides from one `&Framed` / one `Windows`. I did not trace the editor-core `&Framed` lookup to its storage (`likely`).
3. **What is now not asked: DEMONSTRATED empty on the corpus that ran.** I armed an assertion that panics wherever main's value gate would ask and the record gate does not.
   - topo, whole slow set (run 51221531022): 14 failures, which are the head's own 13 plus `two_records_of_equal_values_are_not_read`, the one row built to hit it.
   - sweep + mesh, default set (run 51221535802): 3,534 of 3,534 pass.
   - Not covered: the sweep slow set, which exceeds the probe limit, and editor-core. The body's "Unverified" item on tier 3 stands for those.
   - "Nothing is inferred" is true. A declined reading leaves the pair on the same path main already takes for every tilted one-record pair. It could become `Crosses` only through `shown_to_cross` or the verifier, which the gate does not touch (BY INSPECTION, `likely`).
4. **Pins and mutants.**
   - The two new rows can go red. I read the logs of the author's five mutant runs and they match the table. The mutant branches are deleted, so I could not check the diffs themselves.
   - The kind-check survivor is honestly described: `LocalMemo::frontier` repeats the check.
   - The deleted row's coverage went with the comparison, except that no row pins the widening itself (finding 1).
5. **Measurements: they say what the body says.** I checked by reading logs: the eight witness runs and main's, topo head vs main (13 vs 14, the extra one `cone_fuzz`), mesh (the same 3), census (identical tables), sweep parts `p`–`r` (the same 5) and `s`–`z` (the same 3), the `g`–`o` and `c`–`f` runs (green), and the live-gate pair (both blockers green, seven red on both). One omission, finding 3.
6. **Text and rows.**
   - No ratified text changes: the diff touches no DESIGN, README, `memories/` or `docs/prompts/` file.
   - `surface_bits_equal` going private is right; `declared_chart` (`chart_region.rs:2650`) is its only caller.
   - `work.py lint` passes.
   - One stale sentence, finding 2.

## Findings

1. **MINOR — the widening the PR exists for has no committed pin.** `crates/topo/src/clearance.rs:4350`, rows at `16146`–`16525`.
   - Scenario: add main's value comparison back beside the key check, so a one-record sphere with a non-point lift is refused again.
   - DEMONSTRATED: run 51221544303, 22 of 22 unit rows pass.
   - Every positive row uses `lune()`, whose untilted frame lifts to points. The only tilted row (`lune_tilted(0.3)`, `clearance.rs:16491`) asserts not-read.
   - The witnesses that show the widening (`lune_meridian_probe`) are not in the tree.
   - `sure`.
2. **MINOR — stale present-tense text in an open row.** `work/embedwalk/two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget.md:244`–`246` still says `clearance::one_sphere` reads faces "whose carriers are one sphere as values (one frame, one radius, bit for bit)". The PR adds no dated section there. BY INSPECTION, `sure`.
3. **NOTE — the pins-table runs are not on the frozen head, and the body does not say so.**
   - "This branch alone" ran on `30aad3f75a`, and "with lune-column" on `7686e7362e`. Both are probe commits that are no longer fetchable.
   - The first set was dispatched before `e930e30463` existed. That commit also changes `surface_bits_equal`'s visibility and the module docs, neither a behaviour change.
   - DEMONSTRATED from run metadata, `sure`.
4. **NOTE — in release, the body-through-two-motions guard is weaker than before.** `clearance.rs:4342`.
   - The `placed.is_none()` check is a `debug_assert!`. On main, two windows of one body read through different motions had unequal moved values and were declined. Now one key and one body pass.
   - Reaching it needs a caller that passes `same_body = true` with motions, which `Sweep::run` (`clearance.rs:2730`) forbids, also only by `debug_assert!`.
   - No such caller found. BY INSPECTION, `unsure`.
5. **NOTE — the reading is now asked of box-scalar bodies with wide brackets, and nothing says so.** `embedded` (`clearance.rs:8808`) is generic over `T`. At `Interval` or `Sym` a wide-bracket sphere was always declined on main and is now read. The chart argument holds per realization as far as I can see, but no row and no line of the body covers it. BY INSPECTION, `unsure`.
6. **NOTE — correction to the dispatch.** The brief says "the reading was only ever asked of point carriers before". On main, at 4dee0a21d8, even the single lune balls are not read (123 and 121 splits, run 51162988893) and here they are (63 and 65). So the widened class is ordinary bodies, not only the two-lune witnesses. Verdicts are unchanged (Embedded both ways). `sure`.

## Style

Questions exercised: Q1 (prose and data greps over `clearance.rs` and `chart_region.rs`), Q2, Q3, Q4 (sentence sweep for the old premise across the tree), Q5, Q6, Q7. Q8 only in part: I read `one_chart_rows`, the gate, `window_of`, the call sites and the reader end to end, not all 17,099 lines of `clearance.rs`.

- **Two spellings of "two faces of one body wear one record"** (Q1). `chart_region.rs:2644` has `ptr::eq(body_a, body_b) && fa.record().surface == fb.record().surface`; `clearance.rs:4350` now has the same test on window fields. There is no shared home, and `Body::same_chart` (`euler_ring.rs:1469`) is a third near-neighbour that the body argues against using. This is the fix-mints-a-copy shape: the PR removes an eighth reading of coincidence and adds a second spelling of record identity. `likely`.
- **`Window.record` caches something derivable** (Q7). `clearance.rs:5384`: the window already holds `face` and `body`. `Window` is `Clone` and tests edit its fields, so `record`, `surface` and `face` can disagree in a hand-built window, which is exactly how the deleted row worked. `unsure`.
- **The kind check is made twice on purpose** (Q1/Q7). `clearance.rs:4352` and `4313`. The body admits the redundancy; the code does not, so the next reader will find the first one deletable. `likely`.
- **`one_sphere` checks only `x.surface`'s kind** (Q7). `clearance.rs:4352`: `y`'s kind follows from key and body equality, an invariant no comment states. `unsure`.
- **A row that was vacuous on main is now load-bearing, unremarked** (Q3/Q4). The "tilted rows" assertion at `clearance.rs:16497` was presumably declined by the value gate on main; it now reaches the reader. Its doc still reads as before. `likely` (inferred from the non-point lift, not run on main).
- **A comment carries an invariant the code enforces only in debug** (Q2). `clearance.rs:4332`: "reads one body through no motion". See finding 4. `likely`.
- **The honeone note cites reading 5 by a stale line number** (Q4). `work/honeone/carrier-coincidence-is-decided-by-seven-readings.md:21` says `chart_region.rs:2383`; the function is at `2677`. It predates this PR, which appended to the same file. `sure`.
- **The new two-records row builds its state with `rechart_in_place` and drops no rows** (Q3). `clearance.rs:16366`: that door's doc says the caller drops stranded rows. The row works, as the key-dropped mutant shows the read still succeeds, but it leans on rows surviving a re-chart. `unsure`.
- **A measurement claim without a guard** (Q6). The body's cost note (78 s against 76 s, 260 s against 265 s) is in the PR body only. `unsure` whether anything is owed.

## Ratings

- **Idiom/structure: 4.** A three-line gate replaces a value comparator and a visibility widening; the cost is the duplicated record-identity test and the cached field.
- **Test quality: 3.** The negative rows are real and mutant-backed, but the positive contract (a non-point one-record sphere is read) has no row: run 51221544303.
- **Doc/comment honesty: 4.** The body is candid about the survivor mutant, the unverified items and what the PR does not do alone; it omits the measured shas and leaves one stale row sentence.

## Deviations from what the PR says

- The witness runs measure `30aad3f75a` and `7686e7362e`, not the head: **silent**.
- "The docs that said 'one sphere as values' now say one record": true in `crates/`, not in the two-lunes row: **silent**.
- The kind check is redundant where it stands: **reported**.
- The witnesses do not embed alone: **reported**.

## Runs and what I executed

Mine, all `probe.yml` at default ε on branches based on the frozen head:

| Run | What | Result |
|---|---|---|
| 51221531022 | lost-assertion, topo, `slow=true` | 6,131 run, 14 failed: the head's 13 and the two-records row |
| 51221535802 | lost-assertion, sweep + mesh, default set | 3,534 of 3,534 pass |
| 51221544303 | key and main's value gate together, 22 unit rows, `slow=true` | 22 of 22 pass |
| 51221550014, 51221555057 | key-dropped and body-dropped mutants | cancelled by me while queued, to free runners; the author's logs cover them |
| 51221540252 | panic where the record gate reads a pair main did not ask, topo, `slow=true` | cancelled by me mid-run after the runner notice |

The cancelled 51221540252 would have listed which tests exercise the widened reading, and so whether findings 5 and 6 touch interval-lane bodies.

Read only, not executed: all the code reasoning under claims 1 and 2, and the author's runs 51156796463, 51156805611, 51159258639, 51159270104, 51159287058, 51159296658, 51159306041, 51159314116, 51162988893, 51161151842, 51161168513, 51161178218, 51171266404, 51159222671, 51151612368, 51159235901, 51151624848, 51159245571, 51151632152, 51193395523, 51195802918, 51193427771, 51195846985, 51193318249, 51195754407, 51208319657, 51168168544, 51162980992. Metadata only for 51161196136, 51160215064, 51160215167, 51159228721, 51151617654, 51194403395, 51194359415.

Not checked: the sweep "whole set up to the limit" comparison of 1,614 tests, the 912-verdict by-name claim, and the two 260 s / 265 s timings.

Housekeeping:
- The PR has no comments or reviews, so nothing foreign to report.
- All six probe branches are deleted on the remote (0 remain).
- `clean-lanes.sh` deleted `/home/evan/.local/share/cad-work/review-9774`. I first deleted the local scratch branches, whose remote copies were already gone, so that it would not refuse.
- The session was interrupted once by a reboot. No work was lost; the scratch log copies were, and the figures above were taken before that or re-read after.
