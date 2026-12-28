Review report, PR 12013

## Review report, PR 12013

**Verdict: APPROVE-WITH-FIXES.** No verdict moved in anything I ran or read. The fixes are stale docs, one wrong cross-reference, and test gaps. The naming rule also has soft spots, which should be fixed or stated.

Runs used a topo lib build at the frozen head, with scratch rows and mutants chosen by an environment variable. The clone is restored.

### Claims 1 to 6

1. **No verdict moves: holds.**
   - *Run:* 400 random cases, each two share-nothing brick pairs in one walk, over gaps 0 to 4Kε, five shifts, six depths, six pair budgets, five work bounds and both candidate orders. I compared `Walks` with `WalksAndNames`. Receipt, widths, regions decided and final decision count were equal in all 400. The only change was `Budget` to `BandGap`, 169 times. 37 cases held under both. No case crossed, because my verifier declines every witness.
   - *Inspection:* `scope::decisions()` is a pure read of the innermost frame. Nested frames add their count when they close, and both readings are taken in the sweep's own `unlogged` frame. The bookkeeping feeds no cut and no order.
2. **The right name: mostly.** See MINOR 1 and 2.
3. **The bracket is true when named: holds (inspection).** It is taken only at a candidate's root (`shares_nothing` needs `depth == 0`), so once per candidate. It bounds the whole faces' distance, so no later cell can falsify it. The walk may know something tighter, and the refusal doesn't say so. `near: None` is right, since only pairs with an empty `Shared` get there.
4. **The work bound: I would keep the gap.**
   - `cavity_embedded` passes the constant `GATE_BUDGETS`, and I found no caller that retries with more work.
   - `cavity_refusal_ending` (`shell.rs:1013`) gives both names the same recourse, and the `BandGap` sentence tells the user more.
   - The loss is that the refusal no longer records that work ran out. The `WalksAndNames` doc should say this is deliberate, because `keep_below` still argues the opposite (MINOR 3).
5. **Who reads the difference: nobody acts on it (inspection).** `editor-core/src/verbs/shell.rs:145` passes the refusal through, and `pncad-py/src/tags.rs:2088` tags only `cavity_uncertified`. I found no caller that treats `BandGap` as final. Outside the changed row, I found no test that matches a budget name from a cavity.
6. **Rows:** see MINOR 4.

### Findings

**MINOR 1. At equal spending, candidate order picks the name.** `clearance.rs`, `Stalls::gap`, `most`. Sure, demonstrated.
- `max_by_key` returns the last maximum, so a tie goes to the highest candidate index.
- I took one stalled pair (K·ε/2 apart) and one unstalled pair (ε/2 apart, witness declined), both shifted 0.3. In one window order the refusal is `BandGap` at pair budgets 20, 50, 51, 300 and 2000 and at 2,000 decisions. With the windows reversed it is `Budget` at every one of them.
- Like faces split alike, so ties are plausible in symmetric bodies. My second pair is synthetic: a real verifier would probably prove it a crossing. Coaxial walls are the real unstalled kind.
- Neither the doc nor a row mentions ties. A mutant that takes the first maximum survives.

**MINOR 2. "The one that took most of it" is not quite what is measured.** Same function.
- *Proved pairs still count.* `spent` keeps candidates already proved. If a proved pair took most cells and a stalled pair is the one left open, the budget is named, although the gap is why the question is undecided. Sure; shown on `Stalls` alone, not on a body. The PR body discloses the rule but not this consequence.
- *Cells taken up are not what the budget charges.* `Walk::split` charges final leaves plus queued tasks, and `take_up` counts only pairs read. A pair with a large queued frontier is under-counted, by up to about half. Likely, by inspection.

**MINOR 3. Docs that this PR makes untrue for the cavity.** Sure, inspection.
- `clearance.rs:853-854` (`FINE_SPLITS`): "One that the decision budget stops names that budget, past the floor as above it: more work may answer it."
- The `keep_below` doc says the work bound alone is named over the floor because "more work may answer the question". Its next sentence then names the gap over it, with no reason given.
- The tracker row `main-s-share-nothing-bracket-…` lines 33-37 still says `AtStall { Refuses, Walks }`, and that the cavity asks through `embedded_at_rest`. The new section below contradicts it.

**MINOR 4. What the new rows do not pin.** Sure, demonstrated. I ran the three new rows plus `a_stalled_bracket_refuses_or_walks…`. These mutants survived:
- the named bracket's upper end replaced by `f64::MAX`;
- the two faces swapped in the named gap;
- `take_up` not settling the previous candidate's decisions;
- `keep_below` not settling before it reads;
- `Resolution` never naming a gap;
- the tie direction.

The first two matter most, since the bracket and its faces are the payload. The walk row matches with `..` and asks only `k < hi`. It could compare against what `AtStall::Refuses` returns on the same pair.

Killed: the stopped candidate used in place of the floor's, and no candidate passed from `refuse_below`.

**MINOR 5. A tracker note cites the wrong ruling.** `does-tier-3-prime-….md:40` says "merge 6's ruling 2 can be lifted". The refusal at two vertices is in ruling **3** of `merge-six-readings-that-ask-a-length.md`; ruling 2 is `tangent_edges`' extent. The same note cites ruling 3 correctly earlier. Sure, inspection.

**NOTE 1. A gap can be named where no budget stopped the walk.** `keep_below` swaps a later pair's non-budget refusal (`TangencyUnread`, say) for the earlier floor refusal, and that one can now become `BandGap`. The swap is older than this PR. "A walk that a budget stops" in the `WalksAndNames` doc is too narrow. Sure, inspection.

**NOTE 2. The faces named can change too.** In 9 of the 169 renamed cases the gap's pair was not the pair the budget had named. That is reasonable, but "only the name" should say that `a` and `b` may move. Sure, demonstrated.

**NOTE 3. The shell's choice of policy looks pinned only in `sweep`.** I found no topo row that goes through `embedded_cavity`. Pointing it back at `Walks` should turn only the `sweep` row red. Likely, inspection.

### Ratings

- **Idiom and structure: 3/5.** `Stalls` is small and well separated. But the policy is tested by equality in two places, and seven `Bound` literals each gain a field.
- **Test quality: 3/5.** The same-receipt check under both policies is good. Payload, ties and settling are unpinned.
- **Honesty of docs and comments: 4/5.** The PR body is candid about the work bound and what was not run. Marked down for MINOR 3 and the undisclosed tie.

### Style

Those that matter most come first.

- **Q7, likely.** `Stalls` is inert under two of three policies, held so by `if self.at_stall == WalksAndNames` at two sites (`Bound::pair`). An `Option<Stalls>` would say it in the type.
- **Q1, sure.** The `BandGap { predicate, a, b, separation, near: None }` literal is now written twice in adjacent arms of one match. Probably one of a class, since `BracketBudget` beside it has the same shape.
- **Q1, sure.** `Bound { … }` is spelled out by hand in test modules, and this PR adds another full copy in `first_finding_rows`. Every new field touches them all.
- **Q2 and Q8, sure.** The `AtStall` doc speaks of "Main's callers" and "before the gate took main's bracket". A reader without the merge history can't tell what "main" or "the gate" is. The cavity's reason should stand by itself.
- **Q5, unsure.** The `embedded_cavity` doc, "a budget that a share-nothing pair spent standing off its partner in the band", is hard to parse.
- **Q3:** see MINOR 4. **Q4:** see MINOR 3.
- **Q6, likely.** The one-rule question stays scheduled in its tracker row. The work-bound deviation is disclosed only in the PR body.

### Not checked

- `sweep` was not built, so the re-pinned cavity row, the dome and the fillet turn are taken from the PR body.
- The rest of topo's suite, ε at 1e-6 and 1e-12, clippy, fmt and rustdoc. `work.py lint` is clean, with one warning about a row outside this diff.
- The body's failure lists against the merge base. I saw no red of my own to compare.
- Real verified crossings under both policies: inspection only.
- The function tables in the `merge-six` note against main's PRs: read for sense only.
