# PR 9610 (replay switch): the orchestrator's adjudication (UNBLINDED)

Written 2026-12-20 ~00:10Z, after both reports and before the blind coder's result was read. R1 and R2 as dispatched. Every finding is TAKEN unless marked; the fix list is `probe/briefs/fix-replay-switch.md` on `boxfinish/briefs`.

## Must-fix

1. **The session-box ask on the dual body** (R1 M1, MAJOR; R2 M1, MINOR; both DEMONSTRATED). `Framed::asked_where_it_stands` (`editor-core/src/eval/framed.rs`) and `graft_placed` (`topo/src/boolean/combine.rs`) ask `session_box_at` / `moved_and_asked` of `&Body<Dual>` through `Deref`. TAKEN. It is the unit's central claim (DL3: a verdict is read off the base) and the unit's "deleted here" for a dual's move. It is the same bits, so no verdict is wrong, but the guard is by convention. Fix: the ask at a dual is decided on the base body, by type, through the finished-body trait, not by each door remembering `base()`. A row red under the dual-side ask (R2's `skip_box` parts two documents). The move row's closing text and the PR body follow. I grade it MAJOR: the unit's central guard does not hold as written.
2. **The node-for-node row cannot fail on the finish gate** (R1 M2, MAJOR; R2 M3, MINOR; both DEMONSTRATED by mutants: `skip_box`, `skip_join`, `skip_volume`, `drop_records`/`drop_contacts`, `drop_carried`, `no_flush`, `no_census`, `drop_rows`). TAKEN. All 5 refusing nodes are session-box asks, and the comparison reads only a variant name cut from `Debug`. Fix: documents that refuse `NotFinished` at `f64` (one per gate check family the corpus can reach), refusals compared whole, and each named mutant red under some row (or a written reason it cannot be). `standing()` goes. I grade it MAJOR: the row the unit calls its strongest test is blind to its subject, and the window for it closes with the request unit.

## Fixes

3. "Finding for finding" is false where the copy refuses (R1 MINOR 1; R2 M2). TAKEN as text: a refused copy names one finding, which is among its base's (R2's row pins it). `NotFinished`'s doc, `CopyOutError::finding`, the body.
4. The far brick at a finish refuses `EdgeCertification { OutsideSessionBox }` against `f64`'s `OutsideSessionBox` (R1 MINOR 2). TAKEN as text and R1's row.
5. Seven of eight `CopyOutError::finding` arms unpinned (R1 MINOR 3). TAKEN: pin each, or say why an arm cannot be reached.
6. `r2_m10_di_probes`' census equality compares empty lists (R1 MINOR 4). TAKEN: a document with a non-empty `f64` census, or the assertion goes.
7. The Deref count (R1 MINOR 5; R2 M6). TAKEN: the body and the P2 Deref row carry the wider pattern's count and say what the pattern misses.
8. Cost: 1.23 / 1.26 (R1), 1.19 (R2), 1.17 (author); the probe's `--release` doc; the tour not measured though the unit says it is (R2 M5). TAKEN: one figure at CI's profile with its command; the tour measured or a row; the claim site says how the number is re-taken or why it cannot be guarded.
9. Coverage the hosted run skipped (R1 MINOR 7; R2 executed): the tour, sweep's 21 slow dual rows, and the binaries with doors at a dual the author did not run (R2 M5's 53 files). TAKEN: run them; list what refuses now.
10. Stale prose (R2 M4, nine passages; R1 style: `copy_out.rs`, `census.rs:8286`, `finish.rs:705`, `validate.rs:10085`). TAKEN, swept by a pattern shaped at the gap the PR's own sweep named.
11. Unfiled residue (R1 NOTE; R2 M5): the nested nominal build of a traced profile (R1's row pins 2×; the finish-count row's second exception), 11b's sphere extent scan (R2 N5, on its owner), the gather's double copy-out (R1 NOTE). TAKEN: rows.
12. `hollow_island`'s `every_verb_refuses…` calls no verb, and the split's `Pieces` refusal has no verb-level row (R1). TAKEN.
13. One maker for the pair: `OverBase::new` takes any two halves at ten sites, eight spellings in `props.rs` (R1 style likely; R2 Q1 likely). TAKEN: one maker that takes the dual body and the base's finish. The repeated trait bodies (R2 Q1) as a drive-by.
14. The restated tier-3 premise for a leaf pair at an `Interval` base (R1 and R2, unsure). TAKEN: say which pairs it is true of.
15. A dual's finish runs tiers 1 and 2 and row completion on the dual body before the copy, and `moved_dual` can refuse on the dual's completion after the base's move passed (R1 style, likely). TAKEN: name these in the body's guard list or decide them on the base.
16. The pcert row credits "the switch's review" (R1). TAKEN.

## Argued down or left as notes

- The far brick's premise (R1 NOTE; R2 M6): the brief's "f64 builds it" was the orchestrator's error. The body's sentence is corrected (item 4); nothing else.
- `props.rs`'s two `Arc`s at a dual (R1, unsure): the implementer says whether the leaf pair can share; no change asked.
- `OverBase`'s free `B` and `Replay<Dual64>` nameable (R2, unsure; R2 N6): left; the Deref row may take them.
- `stored_differences` by `Debug` (R2 Q8): pre-existing, not this unit.
- `any(OutsideSessionBox)` after an equality (R2 Q3, unsure): drive-by if it is dead.

## Both review branches

R1 pushed 8 rows (`5c468a361f`), R2 3 (`c79d5178b4`); both add `crates/topo/src/over_base_review_rows.rs`. The fix pass merges both, keeps one copy of the moved-pair row, and keeps every other row.
