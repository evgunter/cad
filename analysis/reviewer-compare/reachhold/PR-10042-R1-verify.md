**Fix-pass verification, PR 10042 at `5df5fc5517` — verdict: APPROVE** (no MAJOR, no MINOR that blocks; 2 NOTEs, 1 text nit)

**Findings**
- NOTE 1 (DEMONSTRATED, sure) — three guards inside `census::wall_comes_back` have no test, beyond the one unpinned rule the PR body discloses. Switching off the depth sign and bound together, the `2·few − depth` bound alone, or the common-stretch check (`pm_census_span_gap`) leaves the PR's 91 tests and its 8 topo unit rows green. My own probes do not reach them either: on prism fixtures both run lists are clipped to the edge's span and the depth is positive by construction for the face itself. They only matter for a coaxial opposite-sense face or a wall shorter than the edge. So the body's "each new rule was switched off in turn and a test goes red … one has no test" overstates by three near-equivalent guards. Either pin them or reword.
- NOTE 2 (DEMONSTRATED, sure) — a wall that pokes through the bore by less than about `few` (2e-8 at default ε) reads Clear, not undecided: gap 3e-9 → Clear, 3e-8 → Crossing. The threshold scales with ε (at 1e-6: gap 1e-6 Clear, 1e-3 Crossing; at 1e-12: 3e-9 Crossing). This is the "second meeting in band" miss the PR body already names; I found no other miss beyond the three it lists.
- Text nit (BY INSPECTION, sure) — none of the old text defects remain. `ContactUnbuilt::Held` doc, the `settle_in_face` / "former `settle_in_plane`" row text, the carrier-check comment ("no operation is known to reach it", held by a unit row) and the new P3 row all read true against the code.

**Each point**
1. **`wall_comes_back` never calls a valid body a crossing — HELD** (DEMONSTRATED on about 300 poses, plus inspection).
   - Walls ending short of, on and past the unit bore: 5 angles × 10 gaps flat, then 3 angles × flat/bulge +0.2/bulge −0.2 × 8 gaps, then scales 0.01 and 100. Every gap ≤ 0 reads Clear; every gap ≥ 3e-8 reads Crossing.
   - Keyway at the second meeting: keyway all along and a window holding the piece's whole height both read Clear (valid); a window shorter than or beside the piece reads Crossing (real overlap).
   - Long darts on the bore (walls 2.5 long, all angle pairs): none Clear.
   - Faces of the edge's own solid: bore ∪ plug ∪ bar in either order and a five-sided plug in either order all build at Tier3Prime with the same records.
   - ε 1e-6 and 1e-12: no valid pose called Crossing at either.
   - Coaxial or nearly equal cylinder faces, by inspection only: `behind(f)` needs the foot line on `f`'s carrier, so a stepped bore of another radius is not read; an opposite-sense coaxial face gives negative depth; a same-carrier second segment is read through its own runs, correctly. Not built as fixtures.
2. **Lean/bend reading — HELD.** Dart grid (2,484 poses) and round grid (336) rerun against the germ oracle.
   - No wrong Clear.
   - The same 44 poses are undecided as at `de0b50eecd` (identical list).
   - Exactly 22 poses changed, Clear → Crossing. All are bore darts with one wall at 90°+1e-2 or 270°−1e-2, wall length 0.3 against a re-entry at about 0.02, so they really are back through the bore. The author's claim is true.
   - No pose that passed before refuses now. `the_bend_keeps_a_grazing_lean_in_band` and `the_planar_twin_is_not_read_clear` are green at default ε.
   - At ε 1e-12 the bend probe reads Crossing. That is correct there (parting 4.5e-10 is decided and the wall re-enters); my assertion assumes the default ε.
3. **`ef_bound_backed` for both confirms — HELD.** Both `finding_*` probes are green at default, 1e-6 and 1e-12. `confirm_d_a_true_record_mutated` and `confirm_d2_within_one_solid` are green. The crossing arm now asks for that crossing's own record (`CutAt::Crossing(g)` → `ee_recorded(e, g)` or `ee_cross_backed`).
4. **Survivors — HELD, with NOTE 1.** Hooks rewritten against the new head; 16 mutants over the PR's 91 sweep tests plus 8 topo unit rows; baseline 91/91 and 8/8.
   - Killed (12): `back_off`, `back_same_face` (only `f == face`), `back_wall_unasked` (10 red), `bend_dropped`, `arm_longer`, `step_large`, `step_zero`, `past_silent`, `across_dropped`, `wedge_unasked`, `ends_unchecked`, `no_carrier`.
   - All seven survivors from the first review are now killed. `step_large`, `past_silent` and `no_carrier` are killed by the new topo unit rows only.
   - Survive (4): `still_unasked` (the disclosed `run_sides` rule), `back_any_depth`, `back_deep`, `back_any_stretch`.
5. **One-face line reading — HELD** (BY INSPECTION, sure, plus tests). `line_runs_through_faces<const N>` is branch-for-branch the old two-face logic: `settles` needs `Some(false)`, so the reordering of the interior test cannot change a result, and the settled-at-0 and settled-at-1 arms, `unknown`, `open` and `held` are unchanged. All Boolean-door probes (producer a1–a7, carry b1/b2, runs c) give REPORT lines identical to `de0b50eecd`: 123 common lines, zero diffs, and the A7 chord ladder as recorded before.
6. **Spline walls and text — HELD.** `a_spline_wall_refuses_undecided` is in the PR's set and green (loft on a rod and on a plate → `FaceThroughEdgeWedgeUndecided`); `wall_comes_back` returns false for a non-plane, non-cylinder wall. No new defect of the kinds the fixes closed turned up.

**Style**: nothing that matters beyond NOTE 1's wording.

**What I ran** (target `/home/user/reachhold-r1-target`, builds through `with-build-slot.sh` with `CARGO_BUILD_JOBS=2` after the coordinator's note)
- Sweep `all` at the head with my probes: 10 back/finding/bend/confirm probes green; 10 producer/carry/runs/keyway probes green; rounds grid green.
- `darts_against_the_germ` is red by design at this head: it asserts agreement with the germ, and the 22 bore poses are the intended change.
- Sub-set reruns under `CAD_TOLERANCE_EPS=1e-6` and `1e-12`. The V1 probes' "MISSED" assertions and the bend probe are default-ε assertions and trip at the other ε for the reasons in NOTE 2 and point 2. No wrong Crossing at either ε.
- The mutant battery above, about 90 s per mutant.
- Not run: the full ci set and the slow families; I rely on the PR's stated runs for those.

**Probe branch**: `reachhold/line-in-a-curved-wall-review-probes`, head `4f1fb6ce1ce744f70274bbc08b037f33fd44b779` — the PR head merged in (merge commit, no rewrite), then one commit. Files:
- `/home/user/cad/.claude/worktrees/agent-affdbf8faa7b82371/crates/sweep/tests/review_10042_probes.rs` (new `back_v1`, `back_v1r`, `back_v2`, `back_v3`, `back_v5`)
- `/home/user/cad/.claude/worktrees/agent-affdbf8faa7b82371/crates/sweep/tests/review_10042_mutants.patch` (the `R1_MUT` hooks against `5df5fc5517`; never applied on the branch's src)

Nothing was pushed to the PR's branch and no PR comment was made. No memory was used and there is nothing to save.
