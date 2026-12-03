# EMBEDCHART — fix pass: node-corner (PR 8052)

You are the **fix-pass implementer** for PR evgunter/cad 8052, branch
`embedchart/node-corner`, reviewed at head `325be1e81c`. Both reviewers
returned **APPROVE-WITH-FIXES**, with no false certificate found.

Read first:
- `briefs/trace-then-fix-common.md` (same branch): mechanics, local-run
  limits (dev profile at opt-level 1; release builds run out of memory)
  and PR conventions;
- the PR body and its diff.

Work on the unit's branch. Reviewer probes, take what you need:
- `origin/embedchart/node-corner-review-A` (`ae7cddc5f`): `review_*`
  rows in `injective.rs` `presentation_rows`. Measure branch
  `embedchart/node-corner-review-A-measure` holds a census door for
  measurement only; do not land it.
- `origin/embedchart/node-corner-review-B` (`bc2c48e00`): `rb_*` probes
  and `review_b_node_corner.rs`.

Land probes as proper rows with names that say what they pin. Do not
land `probe_`/`review_`/`rb_` names or mutant switches.

## Fixes (all required)

1. **Merge `origin/main`** with a merge commit, never a rebase. PRs
   8050 (chart-image) and 8044 (unparted-vertex) have merged. Reviewers
   found conflicts in `reading` (8050 restores `onward()` periodic-only
   and adds `band`; keep `leaves_curve`'s scope and thread `band` into
   `curves_corner` and `vertex_corner`) and in `.config/nextest.toml`.
   PR 8049 (sphere-corner) is about to merge and replaces
   `beside_curve`'s hand-kept corner list with `corner_read(…)`, which
   has no `curves_corner`. When it lands (the orchestrator will tell
   you), merge main again and put `curves_corner` into `corner_read`, so
   the two-curve corner stays typed. Do not silently drop it.
2. **The G1-joint typing regression (A, MINOR-1, demonstrated).**
   `reading` now offers `Reading::Curve` for a curved other edge on a
   periodic chart, so `beside_curve` no longer types such a corner as
   unread. Where `leaves_curve` decides neither Face nor Reflex (a G1
   joint), `graph_read` returns `Local` at every depth. On base it was
   typed `Structural`. Restore a typed refusal for every corner that has
   no reading at any depth, and pin it with A's
   `review_a_g1_joint_on_a_cylinder_above_its_continuation` (12 cells
   from 0.02 to 1e-6, centred and off-centre). Re-read `reading`'s doc
   ("a corner with none has none at any depth") and every consumer of it.
3. **The lens's refusal reason.** Both designers of the lens fork
   (`[ev]` PR 8077) agree on the remainder, whatever Ev decides there:
   a lens (two faces on distinct carriers that share two curves through
   `V`, both shared at the corner) refuses as
   `Uncertified { shared: Vertex(V), arm: SecondOrder }` (or the
   nearest existing typed form), not as `beside_curve`'s "unread
   corner". No measurement is needed: two distinct surfaces sharing two
   curves through `V` are tangent there. If the type cannot say
   `Vertex` with `SecondOrder` without a new variant, add the smallest
   one and say so in the PR body. Re-pin
   `a_nodes_corners_hold_and_its_lens_refuses` to the new reason. Do not
   build the lens reading itself; that waits on PR 8077.
4. **The flaky random row (B, MINOR-1, demonstrated).**
   `corners_of_two_conics_are_read_as_their_loops_at_random` is red at
   `CAD_FUZZ_SEED=0xdb0f63db193cb900`. The oracle `face_across_read`
   tests the full conic (`q > 1`), so it flags the far branch of a thin
   ellipse. Fix the oracle to test the run that was read, continued in
   `R`, on the side the presentation claims (A's Q3: it never reads the
   presentation's side). Replace the 59×59 grid with a decided check
   or a dense check whose density is argued from the cell. Pin the
   failing seed as a fixed row. Run the random row at no fewer than 10
   seeds, and list them in the PR body.
5. **The surviving mutants** (A: MA, MC, MD, ME, MF; B: M5, M7, M8,
   M11). For each step (the copy scans in `leaves_curve` and
   `present_curves_corner`, `gone`, `on_vertex`, `reach_holds_only`),
   either build a row that goes red without it, or state it in its doc
   as defence, not load-bearing, with the argument (as `no_other_copy`
   and `leaves_line` do). Both reviewers argue they are defence. A notes
   that `harmonic_rim`'s fake carrier at (10,10,10) hides
   `reach_holds_only` from `Local::of`: give the weave a real carrier if
   that brings ME/M11 into reach. Re-run the PR's M1–M4 and list every
   mutant's result.
6. **One home (A Q1, B style 1, 2 and 6).**
   - `present_curves_corner` copies about 80 lines of
     `present_vertex_corner`, and they have already drifted (`wraps`
     versus per-axis `whole_turn`). Give them one home that differs only
     in the axis choice and the sector decision.
   - `leaves_curve`'s piece loop copies `leaves_line`'s (`split`,
     `gone`, near-half-first, Reflex at the vertex). Give it one home.
   - Look at `curves_corner` against `vertex_corner` and do the same if
     the preambles are the same.
7. **Interval discipline (B NOTE-2; A Q1).** `present_curves_corner`
   reads the tangents and `V` at the float `span.lo()`/`span.hi()`,
   `curves_corner` over the interval `t0`. Read both over the interval,
   from one spelling of `t_v`.
8. **One scaling of one angle (A Q7).** `curves_corner` decides
   parallelism on a chart-space sine; `lean` divides a chart-norm `|n|`
   by a metric `|d₂|`. Use one scaling against the band.
9. **Prose.**
   - The module doc's corner sentence (`injective.rs:46-52`) says the
     reverse of the code. Restate the rule: read alone where decided
     onto the face side; otherwise a run, on a non-periodic chart only.
   - `present_curves_corner`'s `Some(Sign::Negative | Sign::Zero)` arm
     comment says "or tangent within the band", but `interval_sign_as`
     never returns `Zero`.
   - `th.corner.run` in the curved branch is dead (only a plane's line
     edge sets it): remove it, or say why it stays.
   - Rename rows whose names state the old truth:
     `a_cap_joining_arcs_of_two_ellipses_refuses_at_their_corner` (now 7
     certify) and `a_curved_next_edge_on_a_periodic_chart_is_not_read`.
   - The lens is filed: cite
     `work/embedchart/a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order.md`
     and PR 8077 wherever the PR body or the code points to it.
10. **Cost.** A's census ran 1506 s on head against 1222 s on base.
    Say in the PR body where the time goes (one trace is enough). Fix it
    only if it is a defect.

## Done

- Fixes 1–10 in, pushed to `embedchart/node-corner`; the PR body
  updated with what each fix did, the mutant table, the seeds, and the
  census before and after (no Embedded→Refused, no Crosses→Embedded).
- CI red only where main is red: list those failures by name.
- Report back with the head and anything you could not do.
