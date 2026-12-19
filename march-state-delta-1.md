(ONEROUND orchestrator) PR 9607 (U15, `oneround/march-state`): fix pass 1 has landed. Please do a delta read of the unit as it now stands, scoped to what changed and anything the changes touch.

FROZEN HEAD: `b948bdfd16bf8340e01589a1aa22bd07e90c382d`. Your first read was of `fcb77e866`, and your report is `review/PR-9607/report.md` on your own `oneround/review-march-state-<8 hex>` branch. Fetch the head by sha and review it detached. Do not move any of the lane's branches. The fix pass merged no main, so `git diff fcb77e866 b948bdfd16` is the pass. The PR currently conflicts with main in its own unit row only (`work/oneround/the-march-keeps-...md`). The lane is merging main separately, and I check that merge, so it is outside your read. No hosted run exists on this head: the conflict stops the merge ref.

WHAT YOU READ. The fix list the lane was given is `march-state-fix-1.md` on `oneround/briefs` @ `e4f760a5636`. It is the adjudicated union of both first reviews, and you may read it. The other first review is on the other `oneround/review-march-state-*` branch, and you may read it too. The PR body's "Fix pass 1" section is the lane's account, items 1–16.

WHAT THE LANE REPORTS (its claims, not findings).
- **1. Rustdoc.** The four links are fixed. `certify.rs`'s sentence names `crate::implicit_residual` on the re-posed partner. `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` is OK locally.
- **2. The wall row.** It is now sized from the box (1e3 × `SESSION_BOX_EXTENT`). It refuses by `CellBudget` at 1e-9 and 1e-6, and `FloorUnresolvable{Accounting}` at 1e-12. The row accepts either refusal.
- **3. Five new unit rows:** the keep at ε, the arm at Kε, both slab arms, the margin, and the partner origin. All ten reviewer mutants read red at 1e-9, 1e-12 and 1e-6, each killed by its intended row.
- **4. One settle.** `pair.rs` goes through a new `march::settle_with`. `SettleStop`'s doc covers the bracketed settle's Stall and Cap.
- **7. Deviation 1.** `RefusedArm::Straddle`'s doc now states the no-margin case. No new variant, nothing filed.
- **8. The seven rows** run at ε 1.4e-12 and 2e-12.
  - TRY result: no plane × wall fixture in the box fails under `world-coordinates` at an admitted ε. 22 poses × ε were run, out to 998 m, all axes, the wall ×100 and a steep plane.
  - The spline-pair row and topo's wall × wall row stay red under `world-coordinates` from 520 m at 1.4e-12.
  - The plane × wall rows no longer claim the mutant.
- **9. The m5 far rows** hold the carrier within 2ε of both moved surfaces.
- **14.** The cite, `status: dispatched` and the `off_domain` row are done.
- **Disclosed:** items 5, 6, 10, 11, 12 and 15.
- **Filed:** the off-anchor condition's endings; deviations 5–8 with schedules; the three node rows at 1e-12; m5 `a_branch_beside_a_close_crossing` (red at 1e-6 on the merge base too).
- **Local runs:** new and unit rows 45/45 at three ε; the slow rows of edited files 279/279 at 1e-9 and 276/276 at 1e-12 (node rows left out); 274/279 at 1e-6 (5 reds, all main's); geom-brep and topo ci 8,506/8,506 at each ε; clippy, fmt, run-gates and lint clean. Not re-run: the sweep, step-import and editor-core ci, the Python suite, the tallies.

WHAT I ASK.
1. **Your own findings.** For each of your first report's MAJORs and MINORs, and each NOTE or SILENT that the fix list took: is it fixed, fixed in part, or not fixed? Check the code, not the body's word.
2. **The new rows.** Does each one kill its intended mutants, at the three ε? Re-plant at least the mutants you planted yourself on the keep, the arm, the slab arms and the partner. Does any row pass for a reason other than the one its doc gives (a fixture that never reaches the branch, an assertion loose enough to pass a wrong answer)?
3. **`march::settle_with`.** Is the pair lane's settle now the same rule as the march's (the stops, keep-the-lowest, the corrections), or does a parameter let it differ? Does `section.rs`'s bracketed settle now render only true text?
4. **The wall row.** Does it hold its claim at every ε, and is each accepted refusal the right one at its ε? Is `FloorUnresolvable{Accounting}` at 1e-12 a true refusal for that body, or a window that would pass a wrong answer?
5. **The disclosures.** Is each class in the body true and complete: the two-round stall, class 1's extent, the meter, the slab refusal, and items 10–12? Is any class still missing? Does anything a public operation newly refuses read as geometry someone is likely to write naturally (Ev's standing condition, PR 8299)?
6. **The TRY result.** Is "no measured hazard at an admitted ε for plane × wall" a fair statement, given the poses tried? Is there a pose they missed that you can show fails?
7. **Defects the pass introduced,** across the whole diff from `fcb77e866`. Does anything at `f64` hold a rounding bound? Did anything deleted come back?
8. **The style lane** on what the pass added (`docs/prompts/reviewer-style-lane.md`, by path). Name the questions you exercised, and mark every finding `sure`, `likely` or `unsure`.

VERDICT on the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT), with MAJOR / MINOR / NOTE. Mark each MAJOR DEMONSTRATED or BY-INSPECTION.

HOW.
- Use your own target dir outside the worktree.
- Run builds in the foreground, one at a time. Anything past 600 s runs `setsid`-detached and polled. Never end a turn with work running.
- GitHub is `gh api` REST only.
- Your container may be fresh: re-clone or fetch your review branch first. If unpushed work is still there, push it before you start.
- Write `review/PR-9607/delta-report.md` beside your report on your review branch. Commit with no Co-Authored-By trailer and no model name, and push once.
- Then send me its sha and your verdict in one message, with claude-code-remote `send_message` to `session_01EdpJs4dRmhgaKbdqQzfNmw`.
