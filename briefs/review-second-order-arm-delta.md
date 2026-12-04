# EMBEDCORNER: delta review of PR 8142, second-order-arm (single FULL)

PR 8142, branch `embedcorner/second-order-arm`. The **frozen head is named in your dispatch**;
base main. The dual review read `04fefe7f45`. You read the fix pass on top of it.

**Read:**
- `docs/prompts/reviewer-style-lane.md` in full. Its output section is owed, scoped to the delta.
- The PR body.
- The delta: `git diff 04fefe7f45..<head>`, excluding main merges. To isolate them, use
  `git log --first-parent`.
- Both dual reviews: `review/second-order-arm.md` on `origin/embedcorner/review-second-order-arm-a`
  (`e21d2ae504`) and `-b` (`cf65b6135`). Every finding you check is in them.
- `work/embedcorner/log.md` on `origin/main`: the entries from 2026-12-03 23:00Z through
  2026-12-04 02:08Z. They give the composed rule and what was taken and not taken.

Falsify each claim and mark it HOLDS, FALSIFIED or UNSURE with evidence:

1. **The composed exit.** PR 8153's interim exit, now on main, fires only where the arm itself
   refuses at once: no analytic carrier, or no run (`extent: None` → `EndExit::Never`).
   - Everywhere an arm shape applies, or might after a split (`Zero::Point` and `Zero::Through`),
     the pair splits.
   - The pin mutant (8153's placement restored) reds the kiss, the tangent hole and the box.
   - Find a pair the exit refuses that a split would have read. Find one the exit lets split
     to depth 40 though nothing could ever read it.
2. **One spelling of "tied".** The exit's test derives from the arm's `ties`. Say which ties
   it fires on, against 8153's `tied` set, and whether any tie dropped by the arm's lever
   (one that does not cross) now escapes both the arm and the exit.
3. **The census.** Arm alone vs arm plus the composed exit, in one binary.
   - No `Crosses` and no pinned refusal moves to `Embedded`.
   - The arm's 34 gains are kept.
   - Check what happens to 8153's 8 boss walks (8v1, 11v1, 12v1) and its time saving.
   - Re-pinned rows (`a_solid_holding_a_tied_vertex_refuses_second_order_naming_it`,
     `refuses_at_its_ties`) each pin what is now true, for the stated reason.
4. **The guard rows.** Each of the reviewers' mutants reds its new row:
   - A's `noonside`, `noalong`, `noopp`, `noslope`, `vbigrun`;
   - B's `opp`, `slope`, `onside`, `vlever`;
   - the new `parts`, `sideon` and `stuck`.

   Re-run them yourself, and check that each row is a negative a real body could produce, or
   is documented as a presentation fixture.
5. **`parts` on the opening.** `tied_parted` bands the opening through `parts` at the tie's arm,
   as every other separator in `departure` does. Check the lever is the tie's arm, not the
   cell's.
6. **Mirrored `sides`.** `Tier3Facts::moved(body, map, reflected)`: under a reflection, `sides`
   become `[mate(b), mate(a)]`, `edges` swap, and across, parting and `parting_dir` are mapped
   then negated.
   - Check this against a fresh tier 3 read, as the new slow-set row does, for a turn, a
     mirror, and a mirror composed with a turn.
   - Check that a reader of `sides`, such as check 9's `ray_pair`, now reads a moved body
     correctly.
7. **Refactors change no reading:**
   - `side_on` (one helper for `sign_on`, `curving`, `tied_side`);
   - the `EndRead`/`EndExit` enums;
   - `Tie::parting_dir`.

   The witness rows and both reviewers' earlier mutants still read as before.
8. **Rows and text:**
   - the restored curved-horn row;
   - the P1 `Zero::Through` row;
   - the P2 class rows (the E7 guards tier 3 refuses first; the four-site sagitta);
   - the wedge-end stations row's dated line;
   - the concession citing `folded_lever_arm`;
   - the stale prose fixed.
9. **CI on the frozen head.** Kernel must be red only on main's known reds:
   - the cone-legs row;
   - `recourse_roster`;
   - `offer_rows`;
   - `square_search` (intermittent);
   - the two inherited slow-set rows, `a_cone_cut_out_through_its_base_…` and
     `a_nodes_corners_hold_and_its_lens_refuses`.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-second-order-arm-delta`. Never merge it.
- Use the dev profile.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any
  job over 600 s `setsid`-detached and poll it in the foreground.

**Report** in at most 90 lines:
- verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- per claim;
- findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a short `## Style` section.

Commit it as `review/second-order-arm-delta.md` and push. Do not name your model.
