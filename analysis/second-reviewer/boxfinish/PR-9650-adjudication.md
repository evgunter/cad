# PR 9650 (spline sense gate): the orchestrator's adjudication (UNBLINDED)

Written 2026-12-20 ~12:50Z, after both reports and before the blind coder's result was read. R1 and R2 as dispatched (A is R1, B is R2: A/B byte 120). Every finding is TAKEN unless marked. The fix list is `probe/briefs/fix-spline-sense-gate.md` on `boxfinish/briefs`.

## Must-fix

1. **The side is decided by a raw sign of a chart-unit area, with no band** (R2 M1, BY-INSPECTION; R1 MINOR 1, DEMONSTRATED: the thin rational triangle of exact area +1/15106 reads `Ok(Negative)` at `f64`; R2 N1 on "rounding paid"). TAKEN, and both findings have one fix. The unit's brief said to compare the two ±1s "as the other arms do". Both sibling arms decide the side through a named predicate metered to a length (mean width 2A/P) against the band, with `Zero` exempt. DESIGN `[verdicts]` forbids deciding a sign inside the band, and `[simple.conditioned]` treats `f64` values as real numbers and charges no rounding, so paying it only on the sums is against the house rule as well as false as written. Fix: the spline arm decides through the siblings' metered predicate (one predicate, not a third spelling of it), `Zero` exempt; `f64` reads its nodes as real numbers; the "rounding paid" and "no band and no ε enter" sentences go. R1's thin triangle then reads `Zero` (exempt); its row is un-ignored and asserts it never reads a definite side it does not have. I grade it MINOR but must-fix: a gate's sign decided inside the band is the class `[verdicts]` exists to forbid, and the review brief's "tightening ε cannot flip a verdict" (the orchestrator's criterion) was the wrong test.
2. **Code no PR row holds** (R1 MINOR 2, R2 M2, both by mutants). TAKEN. Both review branches' rows are merged (`boxfinish/review-spline-sense-gate-1` @ `6853c3c22a`, `-2` @ `530f90fe68`); then every named mutant (lune dropped, lune halved, no halving, rings dropped, rings doubled, `Approx` skipped, unread-as-disagree, convention flipped) is red under some row, or the PR body says why it cannot be on valid data (both reviewers argue the halved lune is unseeable because the bound has ≥2× slack, and an honest ring cannot change the outer loop's sign; the body may adopt those arguments, stated).

## Fixes

3. **The ratified README sentence** (R1 MINOR 3, R2 M3): `crates/topo/README.md:892-896` has no main verb, an unwrapped line, and "reads each face's sense bit" overstates. TAKEN. Both reviewers read the added premise as a re-wording that follows the code, and so do I (the code change moves what the sentence describes; CLAUDE.md lets that land with the change). It must parse, state the exemptions, and the PR body says what moved and why it is not a new decision, citing the sentence's provenance (PR 6592, `d0fc180f2a`).
4. **The exemption list is not the code's** (R2 M4; R1 NOTE 8): `Placeholder`, `Periods`, `NoClosedLift` by an empty lift, `Chain(NoBox)` for a non-positive weight. TAKEN: `CurvedSenseInverted`'s doc lists what the code exempts, generated from or checked against `chart_side`'s `# Errors`.
5. **The residue has no file, and three sentences say it does or that there is none** (R1 MINOR 4, R2 M5, M6): "which that row lists", "every face kind now has its sense read", `side_reader.rs:758-762`'s "the premise's one gap" (the planar arm has its own unread residue). TAKEN: file the exemption residue as a row (the practically large class: a wrong-sense spline wall whose loops wind a closed channel, e.g. a periodic tube between two rims), and correct the three sentences.
6. **Stale pointers** (R1 MINOR 5): the dead test name in the claimed row, the two RESTFRONT pointers, IMPORTGATE's note on the arc-bounded cap bullet. TAKEN.
7. **The PR body's unread causes** (R2 M7; R1 NOTE 17): `Unlifted`, not `NoClosedLift`, and the third unread `Approx` face. TAKEN.
8. **One home for "a loop's signed chart area, refined to a sign"** (R1 style Q1, R2 S1, R2 S2). TAKEN as: the spline arm's area reader goes through `topo/src/loop_winding.rs`'s home (its ladder and its lune bound) where it can. If it cannot without rewriting that home, the site says why, and a P2 row names the three spellings (the gate's, `geom-brep` `trimmed.rs`'s `polygon_winding`/`lune_area`, `quad_lane.rs`'s `Turn`) for one home. The implementer decides which with evidence. "The form the spline flux lane integrates" is corrected either way (R1 NOTE 15: the lane's sign is an uncertified shoelace and refuses rings).
9. **Stale prose** (R1 style Q4, Q5; R2 claim 10, S6): `validate.rs:1575`, `:1627`, `:7138`, `injective.rs:706`, the TESSLIE row's line 64, `spline_trim.rs`'s "Three doors read it", `README.md:58`'s home row, the `m5_s10` row names, `every_subset…`'s "and by no other face". TAKEN.
10. **The PR's sweep list misses check 9's spline skip** (R1 NOTE 14, R2 claim 8): tracked already by RESTFRONT's region-arm row, so no new gap; the body's list names it, and names that no gate checks a ring's nesting or winding on a spline face (R1).
11. **`unreachable!` in `chart_side` and in `test_support::spline_chart_side`** for a non-spline surface (R1 Q7, R2 N6), and the helper nothing calls (R1 silent deviation). TAKEN: a typed refusal or a spline-only type, and the helper used or removed.
12. **`kernel_sidecar_fields_match_live_kernel`** is red on five fixtures at the head (R2; R1 did not run it). TAKEN as a check: run it on the merge base; if it is main's, the body says so; if not, it is this PR's.

## Argued down or left as notes

- Uniform rather than adaptive halving (R1 NOTE 12, R2 N3): no honest body needed it; left.
- The exemption's cause typed and then dropped at `if let Ok` (R2 N4): the unit brief's "listed, never silently passed" meant the class is listed (item 4), not a runtime record; left.
- `orientation_refused` carrying spline faces into the region skip list (R2 S8): harmless while that arm skips splines; a line at the site if the implementer agrees.
- Summing the rings (R1 Q7, R2 S4): kept; item 2 covers what a ring can do.
- The check-4 comment's measured fact (R1 Q2, R2 S5): both reviewers' rows now pin it.
- The dispatch's missing "08:30" log entry (R1 NOTE 17's brief part, R2 N5): the orchestrator's error. The entry is on `boxfinish/orchestrator`, not on main; the decision record is `analysis/design-fork/shell-role-before-its-winding`.

## Both review branches

R1 pushed 10 rows (`6853c3c22a`), R2 6 (`530f90fe68`), on the frozen head. The fix pass builds on `bd731eade1` (the implementer's merge of main and three single-wall rows, made after the freeze), merges main again (PRs 9610 and 9104 have landed or are landing), and merges both review branches.
