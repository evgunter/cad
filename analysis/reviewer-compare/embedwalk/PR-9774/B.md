# Review B of PR #9774

Frozen head `e930e30463`. **Verdict: APPROVE-WITH-FIXES.** No MAJOR.

I found no route to a wrong `true`. The fixes are:
- one missing positive row (finding 1);
- PR body corrections (findings 2 to 5).

## Findings

**1. MINOR: the PR's whole purpose is unpinned. The fix can be reverted with every row green.** `crates/topo/src/clearance.rs:4350`, `mod one_chart_rows`. DEMONSTRATED (51221717205). `sure`
- I kept the key check and added the old value comparison beside it: `x.record != y.record || !surface_bits_equal(..)`. That restores the bug this PR fixes, a one-record sphere whose lift is no point going unread.
- All 22 unit rows the PR cites pass under that mutant.
- Every positive row uses `lune()`, whose frame is `ẑ`/`x̂`, so its lift is a point. Both new rows are negative.
- The only evidence for the widening is the two-lunes probe. It is measurement-only, is not in the tree, and refuses on this branch anyway.
- The missing row is small. I wrote one:
  - Build `sphere_lune_sheet_on(Frame::new(origin, ẑ, (cos 0.4, sin 0.4, 0)), (0.3, 1.9))`, sense of the second face AGAINST, then mint.
  - Assert as a premise that the lift is no point.
  - Read the meridian cells shifted by −0.4 in `u`.
  - It is green on the head (51233711442) and red under both mutants (51221717205, 51221722772).

**2. MINOR: tier 3 does not refuse adjacent faces on two records of one sphere, and such a body can go from Embedded to Refused.** PR body, "Unverified", first bullet; `clearance.rs:4350`. DEMONSTRATED (51233711442 head, 51233715390 old gate). `sure`
- I built a unit ball as two lunes through `mvfs`/`mev`/`mef`, the second face on `FaceSurface::New` with the same sphere.
- `describe_at_rest` gives both meridians an `OnPair` description. Tier 3 answers `Ok(())` and the body finishes.
- So the fork designers' belief is false. The body should state this result instead of listing it as unverified.
- The lost reading, at default ε and 65,536 pairs. The one-record control is Embedded with 0 splits at every width:

| Lune width | Head, two records | Old value gate, two records |
|---|---|---|
| 1.6 | Embedded, 220 splits | Embedded, 0 |
| 0.1 | Embedded, 1,962 | Embedded, 0 |
| 0.01 | Embedded, 26,832 | Embedded, 0 |
| 1e-3, 1e-4, 1e-5 | **Refused `Budget(Pairs)`** | **Embedded, 0** |

- The direction is the safe one, a refusal.
- I found no operation in the tree that leaves this state (BY INSPECTION, `likely`):
  - import joins two sphere records that face one way, and refuses at the build when they face opposite ways (`step-import/tests/records_follow_the_file.rs:494`);
  - booleans, the n-ary fold and merges end on one record;
  - revolve shares one key across arcs of one circle.
- The two producers the README excepts, the split's flush section and the chord join, re-chart onto planes (`work/onedoor/split-and-chord-coincidences-leave-two-records.md`).
- So the state is reachable today only through the construction API. The rule fits DESIGN ("two distinct records at rest are two surfaces"), so this does not block. The body's "Verdict changes on other bodies: None found" needs this exception.

**3. MINOR: the cost is understated.** PR body, "Cost". Read from the cited logs (51156796463, 51162988893, 51159258639). `sure` on the numbers, `likely` on the cause.
- "78 s for 17,962 splits against 76 s for 65,526" is about 4.4 ms a split against 1.2 ms, or 3.7 times. For `unit − off` it is 4.4 ms against 2.3 ms, or 1.9 times.
- The body does not say that where the budget is still spent, the time grows. At 1e-6 on this branch alone, `union` takes 233.5 s and `unit − off` 209.6 s. At default ε on main they take 76 s and 150 s.
- Runners differ, so treat the ratios as rough.

**4. NOTE: the comparison with main at the other three ε was never measured.** PR body, "Verdict changes on other bodies". `sure`
- The body says the refusal was "`Budget(Pairs)` on main" and that "at 1e-6 it stays `Budget(Pairs)`".
- The only witness run on main is at default ε (51162988893). The pins table states this correctly; the later sentence does not.

**5. NOTE: the reading is now also asked over parameter boxes, and nothing says so or pins it.** `clearance.rs:4336`. BY INSPECTION. `likely`
- The old point-bracket test excluded any sphere with a non-degenerate `Interval` datum. Those are now read.
- I believe this is sound (claim 1 below). But every `one_chart_rows` row is `f64`, and the PR's CI skipped the `interval` job.

**6. NOTE: `Window.record`'s doc claims more than it holds.** `clearance.rs:5382`. BY INSPECTION. `sure`
- "Two windows of one body on one record are on one carrier" is false where one window is read through a motion, since `window_of` then stores the moved carrier.
- `one_sphere` guards this only with a `debug_assert`, as does `Sweep::run`. The one production door that asks injectivity, `embedded`, passes no motion, so it is not reachable today.

## The six claims

1. **Soundness: holds.** BY INSPECTION. `likely`
   - `one_sphere_meets_on_shared` takes only marks, cells and the door. `sphere_frontier` reads only the boundary. Neither reads a carrier value.
   - At wide data the argument holds realization by realization: marks enclose every realization, a cluster wider than `chart_slack` refuses, and `Out` is a definite answer.
   - Certification really is checked elsewhere: `carrier_lifted`, through `certified_lift`, refuses if any bracket does not certify.
   - Correction: finiteness and equality are not re-checked as such. One record makes equality moot, and the reader uses no carrier value, so neither matters.
2. **Identity: holds.** `likely`
   - Both windows borrow the body, so it cannot change between them.
   - Sense does not move the chart. An overlapping pair fails at the stations.
   - Capped windows are refused first.
   - `embedded` passes the same `Windows` for both sides, so `ptr::eq` is always true there. It is a cheap guard that errs toward refusing.
3. **What is not asked:** a verdict changes only toward a refusal in everything I ran, but it does change (finding 2).
4. **Pins and mutants:**
   - Both new rows can go red, and the five mutant runs say what the table says. I read their diffs and logs.
   - The surviving kind-check mutant is honestly described.
   - Deleting `two_carriers_not_one_sphere_are_not_read` loses nothing that still matters for radius, centre, axis or seam. The uncertified-datum case now rests on `window_of`, and my search found no row naming that refusal (`unsure`).
   - The gap is finding 1.
5. **Measurements:**
   - I re-derived the topo, mesh, census and in-parts sweep comparisons from the logs, by test name. They match the body: 13 and 14 topo failures, 1,614 common sweep tests, 698, 446, 791, 912 of 1,192, and an identical census table.
   - The gate runs match: 9 red on the base, 7 plus the probe on the head.
   - The exceptions are findings 3 and 4.
6. **Text:**
   - No ratified text changes.
   - No mention of the value comparison is left in code. What remains is history (`docs/second-reviewer-log/rows/PR-9355.md:58`) and the tracker note.
   - Making `surface_bits_equal` private is right.
   - `Window.record` is in the right place.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. **Q8 not done:** I read the regions of `clearance.rs` and `injective.rs` that this touches, not either file end to end.

- **Q4/Q5, a half-swept class.** The phrase "two faces of one sphere" still states the reading's scope, and that is no longer the gate: two faces of one sphere on two records are not read. Sites: `clearance.rs:72`, `2266`, `3634`, `3794`, `4325` (the summary line of `one_sphere` itself), `6948`, `7152`, `16146`; `injective.rs:50`, `187`, `5534`. The PR fixed only the "as values" spellings. `sure` that they remain, `likely` that they matter.
- **Q3.** The walk half of `two_records_of_equal_values_are_not_read` asserts only `certified == 0 && discharged == 0`. A refusal for any unrelated reason passes too. It does not assert that the pair split. `likely`
- **Q3/Q7.** That one row carries four claims: two records, the walk, back on one record, and a cloned body. Two different mutants redden the same test name, so only the message separates them. `unsure`
- **Q1.** "One key in one body" is now spelled by hand in both `one_sphere` and `chart_region::declared_chart` (`ptr::eq` plus key equality). It is the same identity question with no shared home. `likely`
- **Q1.** The kind check stands in both `one_sphere` and `LocalMemo::frontier`. The body discloses this, but the code does not, so a reader cannot tell which one is load-bearing. `sure`
- **Q2.** `one_sphere`'s doc is about as long as its body, and explains the motion case that only a `debug_assert` enforces. `unsure`
- **Q6.** The body's first "Unverified" bullet had no row or schedule. Finding 2 now answers it. `sure`

## Ratings

- **Idiom/structure: 4.** A value comparison is replaced by a key, and a second reader of `surface_bits_equal` is removed.
- **Test quality: 3.** The negative gates are well pinned, but the behaviour the PR adds is not.
- **Doc/comment honesty: 4.** The body is unusually candid and its run ids check out. It is marked down for the cost framing, the unmeasured ε on main, and the scope phrases left behind.

## Deviations

- The PR alone does not embed the witnesses: **reported**.
- Fewer pairs are asked where two records hold equal values: **reported**, but its effect on verdicts is understated.
- The reading now reaches non-degenerate interval carriers: **silent**.
- Commits with a co-author trailer: **reported**. It says the first three; all three PR commits up to the frozen head carry one.

## What I executed and what I only read

Executed, all `topo` at default ε:

| Run | What it ran |
|---|---|
| 51233711442 | head plus my rows (`b3e572336c`) |
| 51221717205 | key and value mutant (`687a54b5ec`) |
| 51221722772 | value-only mutant (`abca710fe1`) |
| 51233715390 | value-only mutant, lune widths (`b5a32e2ae6`) |

- The measurement rows panic by design, so each of these runs shows as a failure.
- I cancelled or superseded 51221711919, 51230987048 and 51230999355. They settled nothing.
- I did not run any ε other than default, any `Interval` row, or this branch merged with today's main.
- Everything about the author's runs comes from reading their logs.


**Cleanup:** my five probe branches are deleted, and `clean-lanes.sh` removed the workspace.
