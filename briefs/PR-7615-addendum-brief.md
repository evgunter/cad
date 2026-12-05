# PR 7615 — the addendum: the integration with the join's split, the delta-fix pass and two merges of main, at `8851f0af837f30c6b68579b8250bb3b378eaa86d` (12:15Z 2026-12-05)

Your delta review was of `0c8419b36d`. This is the addendum that brief
promised. It is the same file for both reviewers; you still work apart. Read
no branch under `analysis/`; of PR 7615 only its description and check runs;
nothing of PR 8033, PR 8233, PR 8244 or their threads. PR 7573 and PR 8301
are merged: their code on main is the tree's and you may read it, not their
threads. Commit, push and post nothing. Your report names no model.
Everything below that the implementer "says" is its claim: verify, do not
trust.

Your container has probably been rebuilt. Say what you had to rebuild.

**The head.** `git fetch origin tesslane/certificate-decides main && git
checkout --detach 8851f0af837f30c6b68579b8250bb3b378eaa86d`. The main it holds
is `8c59af5f8e8` (second parent of its last merge): the base for every
differential. Since `0c8419b36d`, first-parent, oldest first:

- `62ab3ba31f0` **the merge of the join-split branch** (PR 7573's, at
  `0ac014e78ff`): `trimmed.rs` in 20 hunks, `curved.rs` in one, two pins
  files, two tracker rows both kept
- `65c13b56fce` the pins the two units move together; the cap row's
  witnesses; the bisector oracle from δ·A
- `54aa50ecb7b`, `3abc4784ae7` the delta-fix pass, items A to N
- `32dd21f5eb8` a merge of main (PR 7573 as merged); one conflict, a tracker
  row
- `8851f0af837` a merge of main (PR 8301 in it: `walk::loop_polygon` returns
  `LoopPolygon`, `curved::grid_counts` takes `wrap_strip` and floors the
  spindle arm's rows); no conflict

The fix pass answered the adjudicated union of the two delta reviews, which
does not say whose each item was: `briefs/PR-7615-delta-interim-findings.md`
and `briefs/PR-7615-delta-final-supplement.md` on this branch
(`tesslane/review-brief-ruled`), items A to N. The integration's two rulings
are `briefs/PR-7615-integration-ruling-1.md` and `-2.md`.

## What I ruled between the two heads, for you to attack

**R-A. The latitude-68° cap cell is held to less than it was.**
`snowman::a_cap_thinner_than_delta_encloses_its_volume`, lat 68°, az 0°,
h 0.03, δ 0.1: 0.6576 of its volume on the join's unit alone (sizing at half
δ), 0.2437 on the integrated tree (sizing at δ). I ruled it a member of the
open three-face family
(`work/tesslane/a-thin-cap-clipped-by-a-third-face-meshes-nearly-flat.md`,
under `crates/mesh/README.md`'s "δ does not bound volume") and moved it
beside the latitude-45° cell: closed and positive, share not pinned. Its δ
0.05 cell became the third witness of the foot (0.6576 at the foot,
`FoldedTriangle` at the chart midpoint). This is a relaxation of a pinned
row. Attack it: is the mechanism the PR gives the true one (read the join's
split list for the cell); is the row still a detector of the foot (run the
midpoint mutant); is anything in it refused, open or non-positive.

**R-B. The correction's point rule stays though its property row is a fit.**
A review measured the rule against a centroid and the longest free side over
21 forced cells: it meshes 11, the centroid 10, the longest side 4. I ruled
the rule stays, the docs say "not shown better than a centroid", and a P3 row
carries the question
(`work/tesslane/the-corrections-point-rule-is-not-shown-better-than-a-centroid.md`).
The implementer did NOT reproduce the grid. Attack: is every sentence about
the rule now true; would you have merged a rule held by one fitted cell.

**R-C. Two refusal arms no valid body reaches are kept.** The rectangle
lane's correction refuses typed where the point would land at a vertex or on
a constraint. Over 245 forced cells of valid bodies neither is reached (the
first only by the strutted cap, which is outside the contract; the second only
with the rule mutated), and a build that skips where this one refuses answers
every cell alike. I let both stand as typed refusals with docs that say no
row holds either on a valid body. Attack: is that the right disposition under
this repository's rules (fail loud; no code kept for what cannot happen), and
is the search that found neither a search or a sample.

**R-D. The order of the two cures.** The doc section says: within one
attempt, fold then correction; a fold at the fold budget's end refuses with no
correction tried; both cures' points are kept; two budgets are two counts;
across attempts a face can run fold, correction, fold. Attack each of the
five against the code and against one traced face
(`a_trimmed_face_cut_beside_its_pole_builds` is said to read 24 sphere
meshings: 18 with no rebuild, 3 with four fold rounds, 3 with six, no
correction round, worst certificate 0.952 δ).

## Claims to falsify (each briefly; this is an addendum)

1. **The merge of the join-split branch lost nothing of either unit.** Read
   `62ab3ba31f0`'s resolution in `trimmed.rs` and `curved.rs`. On this head:
   no chart-lane face sizes below δ (this unit's claim); the join's conditions
   hold as PR 7573 stated them (the 636-cell cap class: 0 refused, 0 flat, 0
   negative; the bored ball nowhere refused or non-positive where main is
   positive).
2. **Items A to N, one by one**, done as the PR description says, with the
   file and line it gives. In particular: A (the "no builder exists" sentence,
   false in three places); F and G (the forcing seam
   `correction::first_guess_target` coarsens the target, δ·scale², so the
   cells that panicked under a review's probe no longer do: re-run yours); H
   (`chart_centroid`'s premise); M (one home for the sampler).
3. **The pins the two units move together** are each shown on either unit
   alone: the quarter-turn funnel `[1214,420]` / `[558,420]` → `[544,420]`;
   `route_rows`' slab row; `rowless_cylinders`' table from six cells to four
   (`BEYOND_THE_BOUNDARY`, each cell's mechanism as measured).
   `d9_mesh_goldens` did not move.
4. **"What moves", re-attributed.** 18 patch records hold more triangles than
   on main (15,606 matched face keys, ε 1e-9): four cylinder faces of the
   cut-wall row (two by the correction, two by the join's split), two planes of
   that row and twelve plane records of the needle funnel and the ringless
   cone row (the join's split); no cone face. The earlier attribution is said
   to have been wrong. The base log it reads was taken on main at
   `080fefddfe`, not the main this head holds: say whether that matters.
5. **The mutant table**, re-counted on `32dd21f5eb8`: correction off 19 rows
   red; a correction round counted against the fold budget 1; centroid 7;
   longest free side 8; the `free` filter dropped 2; constraint side
   preferred 12. Run at least the first two and one of your own.
6. **The merge of PR 8301.** `curved::grid_counts` carries both
   `row.steps(correction::first_guess_target(delta))` and main's row floor,
   the floor after the sizing. `sweep`'s `the_football_revolves` passes
   whole (17 rows) at the default ε, 1e-6 and 1e-12, and where the floor
   fires the band is still 7 points and 16 triangles.
7. **Docs**: present tense, no history, no measured number that no test
   holds (items J and L moved them to the PR description's new section);
   `crates/mesh/README.md` line 140 against main's.
8. **What ran where**, as the description's last section gives it: the whole
   list on `32dd21f5eb8`; on the pushed head only fmt, lint, gates, clippy,
   `mesh`'s fast set at three ε and the football file. At ε 1e-12 four reds
   said to be main's own (`d9_mesh_goldens`' two rows, `the_one_slit_band`,
   `perf1_torus_sizing`); in `sweep`'s meshing modules 13 reds said to be
   the 13 red on main alone. Check on the base what you can afford.
9. **Hosted CI on this head**, job by job; which reds are main's by checking
   main.
10. **The tracker**: the new P3 row; the family row's evidence line; the
    lone-ring row's corrected sentence; `python3 scripts/work.py lint`.
11. **Anything the pass broke that this brief does not name.** Read
    `git diff 0c8419b36df 8851f0af837 -- crates/mesh crates/sweep/tests work/tesslane`
    by commit, main's own changes aside.

## Report

At most 90 lines: **Verdict** (APPROVE / APPROVE-WITH-FIXES /
NOT-MERGEABLE-AS-IS / REJECT) on this head; R-A to R-D each answered (agree,
or what you would rule and on what measurement); each claim held, corrected
or falsified with what you ran; findings as MAJOR / MINOR / NOTE, each
DEMONSTRATED or BY-INSPECTION, with file and name; the style questions you
exercised on the delta, and the three rubric scores if they moved; what you
executed and what you only read. Send any MAJOR the moment it is
demonstrated, with its source, and an interim if your runs pass 45 minutes.
One build chain at a time, built narrowly; a job that could outlive a 600 s
foreground call is launched detached with its output to a file and polled;
delete build output you no longer need. Send the report with the
`send_message` tool of the claude-code-remote server to
`session_01BJC3B1cF4p5C8uaoTcK91p`, then end your turn.
