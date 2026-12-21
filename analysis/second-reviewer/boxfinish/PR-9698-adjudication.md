# PR 9698 (collapsed-side lever): the orchestrator's adjudication (UNBLINDED)

Written 2026-12-21T01:07Z, after both reports and before the blind coder's result was read. R1 and R2 are as dispatched (A is R1, B is R2: A/B byte 214). Every finding is TAKEN unless marked. The fix list is `probe/briefs/fix-collapsed-side-lever.md` on `boxfinish/briefs` @ `fefe9d340b`; its item numbers are given below.

## Must-fix

1. **Length bound past a closed chart's cells** (R1 M-1, DEMONSTRATED at the unit, reach BY-INSPECTION; R2 M1, DEMONSTRATED at the unit and exhibited reaching `chart_side` on the square tube's seam face). BILATERAL MAJOR. TAKEN as MAJOR. The sign is unaffected, but the unit's stated soundness of the band posture is false. Fix: read the window through the period, as `read_window` does, or exempt by name; un-ignore both rows. (Item 1. R2's style note on the two readers' handling of a closed channel folds in.)
2. **The PR's row turns the slow-set scan row red** (R2 m1, DEMONSTRATED). R1 did not raise it. TAKEN, must-fix: a red that a nightly would show. (Item 2.)
3. **No tile cap** (R1 m-1, R2 m3, both DEMONSTRATED; R1 S6). TAKEN, must-fix: the old path failed fast, and every sibling bound is a named cap. (Item 3.)
4. **Folds newly decided** (R1 m-3, MINOR, DEMONSTRATED; R2 n3, NOTE, run). Raised by both at different severities. TAKEN as must-address: the implementer argues the sign at a fold or exempts it. The body states the reach either way. (Item 4.)
5. **Quartering gated on element > 0, not on the margin** (R2 m2, DEMONSTRATED; R1 S7). It is the same family as **one global sup ceiling** (R1 S3: a fresh instance of the defect the unit closed, 0.0017 against 0.97). TAKEN: fix in reach, else a P2 row with the numbers, and the body's "every read decided" is scoped. (Item 5.)

## Fixes

6. Structure: parallel rung arrays and `unreachable!` (R1 S1, R2 style); the duplicated `side` closure (R1 S2, R2 style); `Tiling::isometric`'s zero-area tile (R1 S8, R2 style). TAKEN. `Tile.area` / bare pairs (R1 S9, unsure): optional. (Item 6.)
7. Docs: `NoLever` (R1 S4, R2 style); `Thin` (R2 style); `Tiling::of`'s third `None` (R1 S5); `deepen`'s doc (R1 S5, R2 style); `side_reader.rs:764` (R2 m5); README:58 (R1 S11); the class of citing an exemption by its row (R2 style, a class: the implementer greps for it). TAKEN. (Item 7.)
8. Body: "point values" (R1 n-1, R2 n5); the claim-9 gauge as measured on merged code (R2 n8; R1 n-4 agrees on the least-singular-value gauge); "none was built" (R1 m-2, R2 m4); the still-exempt class's cost (R1 silent deviation); the RESTFRONT measurement (R1 S10, R2 style). TAKEN. (Item 8.)
9. Mutants unseen (R1 m-2, R2 m4: the same five) and no topo row quartering a tile (R2 m4). TAKEN: both rows branches merged, and the mutant table is extended to items 1 and 3. (Item 9.)
10. The window shift is a plain `f64` add at `Interval` (R2 n5, unsure). TAKEN as a check. (Item 10.)
11. `spline_face.rs:423`'s whole-sheet floor (R1 S12, R2 n9, both unsure). TAKEN as follow-or-file. R2's five single-process topo reds: TAKEN as a check. (Item 11.)

## Argued down or left as notes

- The layer cake in place of per-cell clipping (both): an improvement, kept.
- `element > 0.0` as a raw compare (R1 n-2): harmless; item 5 may move it.
- The lens-blade red on the merge base (R1 n-6): main's, already filed (`work/green/a-lofted-lens-blade-row-fails-in-a-release-build-and-no-row-holds-it.md`).
- The claim checks that held: sign (R1 n-3, R2 n3), Floater (R1 n-5, R2 n2), tile bounds (R2 n1), no sign change in the corpus (R1 executed, R2 n4), cost (R2 n6), the PR's mutants re-run (R1, R2 n7), the sweep's dispositions (R2 n9). No change asked.
- The stale rows-branch name in both briefs (R1 n-7; R2 in its rows section) was the orchestrator's error, corrected to both slots alike at 23:31Z.

## Classes logged

- A single global ceiling or floor over a window meters every piece at the worst tile's rate (R1 S3). It is a fresh instance of the defect the unit closed; it is fixed or filed via item 5.
- Exemption classes cited by their row id in several docs (R2): the implementer greps for them under item 7.

## Delta reads at `e33037882c` (both NOT-MERGEABLE-AS-IS), adjudicated 2026-12-21 06:15Z

Fix list: `probe/briefs/fix2-collapsed-side-lever.md` on `boxfinish/briefs` @ `53ff2e96ac`, sent 06:15Z.

| finding | R1 | R2 | call |
|---|---|---|---|
| Tile cap caps the first tiling; >64 cells read `NoLever`, flipped top passes (regression vs main) | M-1 | D1 | TAKEN, MAJOR, bilateral |
| `f64` outward rounding loses a far-side face by one ulp (regression vs main) | — | D2 | TAKEN, MAJOR, R2 only |
| Honest walls read `Fold` (budget's end read as a fold; corner tangency) | m-1, m-2 | D3 | TAKEN, bilateral |
| Fold beside a collapsed side reads a side; claim 3 false | m-3 | D4 | TAKEN (fix, or narrow and file), bilateral |
| Cap's row held by wall clock, not red at opt 1 | m-4 | D5 | TAKEN, bilateral |
| No row pinned the open-channel check | — | D6 | TAKEN (row pushed), R2 only |
| Cap has no name of its own in `ChartSideUnread` | S1 | style | TAKEN, folded into item 3 |
| Two notions of collapsed side | S2 | style | TAKEN |
| `read_tile` returns `Option<(Tile, ())>` | S4 | style | TAKEN |
| `on_collapse` rests on float `==` | — | style | TAKEN (state or carry a flag) |
| `Tile::anywhere` never exercises `speeds_over` | — | style | TAKEN |
| `TILE_READS` also bounds `shifts` | S5 | — | TAKEN (light) |
| Margin closure about 90 lines | S6 (unsure) | — | not taken (taste) |
| `moved_out` at `f64` against the module's posture | — | style | DUPLICATE of D2 |

Both reads executed: probes on main and the head, mutants by runtime switch, corpus slices at several ε. The delta reads are not blind-coded (rule 7 measures the concurrent first reviews); they are recorded here.

## Second delta reads at `d7676ab601` (both NOT-MERGEABLE-AS-IS), adjudicated 2026-12-21 10:05Z

Fix list: `probe/briefs/fix3-collapsed-side-lever.md` on `boxfinish/briefs` @ `aa2a05bb5f`.

| finding | R1 | R2 | call |
|---|---|---|---|
| Off-zero domain: box moved back to chart coordinates meets no tile; `NoLever`/`Spent` where main reads `Positive` | M-1 | E1 | TAKEN, MAJOR, bilateral |
| The PR's far-side row's fixture bakes the rounding into its knots (`dome_on`) | — | E1 (own helper) | TAKEN, R2 only |
| Rational far-side piece reads `NoLever` (named residue, no row, measured reach ~3/4) | m-3 | E2 | TAKEN (fix if it falls out, else file P2), bilateral |
| Honest wall (tent crease / cone over sharp rim into a collapsed side) spends the budget on the fold test | m-1 | E3 | TAKEN as a filed P2 class row (main read `NoLever`), bilateral |
| Unpinned terms: `unresolved` / Fold-named-when-spent / first tiling charged / `borders`→`touches` | m-2 (unresolved, borders) | E4 (unresolved, Fold-name, first tiling) | TAKEN, bilateral on `unresolved` |
| Cost: every collapsed wall runs to the budget's end | n-7 (partial) | E5 | TAKEN into the body; cheaper rule if small |
| One box in two coordinate systems | S1 | — | DUPLICATE of M-1 |
| `Fold` vs `Spent` decided by budget; raw `< 0.0` on point normals | S3, S4 | style | folded into E3's row |
| `Spent` names three causes | — | style | TAKEN (doc) |
| `borders` float `==` across neighbouring cells | — | style (unsure) | not taken (no case shown) |
