# EMBEDCHART — fix pass: sphere-corner (PR 8049)

You are the **fix-pass implementer** for PR evgunter/cad 8049, branch
`embedchart/sphere-corner`, reviewed at head `01258e6d80`. Both
reviewers returned **APPROVE-WITH-FIXES**, with no false certificate
found.

Read first:
- `briefs/trace-then-fix-common.md` (same branch): mechanics, local-run
  limits (dev profile at opt-level 1; release builds run out of memory)
  and PR conventions;
- the PR body and its diff.

Work on the unit's branch. Reviewer probes, take what you need:
- `origin/embedchart/sphere-corner-review-A` (`747c01acc2`);
- `origin/embedchart/sphere-corner-review-B` (`7bc4779543`).

Land probes as proper rows with names that say what they pin. Do not
land `probe_`/`review_` names or mutant switches.

## Fixes (all required)

1. **Merge `origin/main`** with a merge commit, never a rebase. PR 7974
   merged under you; conflicts are in `.config/nextest.toml`,
   `self_intersection_proves_injectivity.rs`, `injective.rs` and
   `work/embedcorner/a-lunes-cavity-refuses-its-shell-at-interval.md`.
   `Unpresented::Structural` now carries a `Stuck` site. Reconcile your
   lune re-pin with main's
   `a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement`:
   one row, the stronger claim, both histories kept in the work row.
2. **A soundness row on the meridian arm.** Mutant M8/M11 (the azimuth
   rate's sign flipped) certifies a reflex meridian corner and no row
   goes red. Land A's `review_a_meridian_corner_convex_and_reflex` or
   B's `review_b_meridian_corner_reflex_matrix` as a row. Show the
   mutant red.
3. **The turn shift.** M5 and M9 survive: `toward` has no effect on any
   row. Pin it with a row that goes red without it (A's ±π-cut probe
   goes red only by refusal: make the row assert the reading, not just
   "not certified"), or delete it and say why it is not needed.
4. **Redundant guards.** The sphere arm's width test (survives M8/M11
   alone) and `ρ² > 0` (M7): pin each with a row, or delete it with the
   argument in the PR body.
5. **An independent oracle.** The sphere rows' expected rates come from
   the code under test's own formulas. Compute them with `point_eval`
   and central differences, in a turned frame.
6. **`OnSphere` is interim.** It encloses the 3-D carrier inside
   `injective.rs`, against the curved-presentation decision
   (`work/embedchart/curved-presentation-reads-plane-and-cylinder-images-only.md`).
   Say so at the code site, with a pointer to that row: whichever of PR
   8049 and PR 8050 lands second replaces it with the lifted row. If 8050
   has merged by the time you finish your merge of main, do the
   replacement here instead, or file it as a row if it is more than a
   pass's work.
7. **One unread-corner predicate.** `beside_curve`'s and `poses_of`'s
   `unread_corner` differ (`vertex_corner` is missing from the latter).
   One home; say which reading is right and why.
8. **One pole constant.** `FRAC_PI_2` and `pole_latitude` both name the
   pole. One home. Fix comment N1 (`<` treats `FRAC_PI_2` as the pole).
9. **Docs:**
   - `Reading::Line`'s doc should list the sphere;
   - `chart_curve`'s "Form::of's to say" doc;
   - `reading`'s "kinds" doc;
   - `posed_use`'s doc;
   - the `cone_regular` citation at the carrier row's line 146;
   - the self-intersection test's module doc: its historical clause
     (present tense only).
10. **"What moved"** in the PR body: list
    `a_pierce_ring_beside_a_sphere_island_stays_outside`,
    `a_hemisphere_base_and_a_brick_bottom_are_cut_alike_in_either_order`
    and `a_bar_through_a_ball_builds_under_every_boolean`.
11. **Name nit:** an azimuth type is reused for latitude. Name it for
    what it holds.

## Done when

- Everything is pushed and CI is run.
- The PR body is updated in place: a "Review fixes" section, and the
  mutants table extended.
- `python3 scripts/work.py lint` passes.
- Your final message lists each fix with its commit and evidence. It
  does not name your model. Commits carry no Co-Authored-By trailer.

Do not merge.
