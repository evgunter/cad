# PR 7615 — addendum fix list (TESSLANE orchestrator, 2026-12-05)

Both addendum reviews of `8851f0af83` are in: APPROVE-WITH-FIXES twice,
no MAJOR, no code defect found, the per-face differential against the
base clean (no face lost, gained or changed in refusal). This is the
adjudicated union; it does not say whose each item is. Every item is
TAKEN unless it says otherwise. Rulings R-A to R-D stand, with what
items 3 and 5 add.

One push at the end (docs and tests only are expected; if any item
turns out to need a change to non-test code, stop and tell me first).
Before it: merge `origin/main` (it has moved; check `git merge-tree`
first and tell me if anything but the log conflicts), clippy, the gates,
`work.py lint`, `mesh` whole with its slow set, and the `sweep` files
you touch.

## Text that is untrue of this head

1. **The point rule's grid is the retired seam's.** `correction::point`'s
   doc, `trimmed::tests::a_first_guess_four_times_coarse_meshes_under_the_rule`'s
   doc, `work/tesslane/the-corrections-point-rule-is-not-shown-better-than-a-centroid.md`
   and the PR body cite a 21-cell grid taken under steps × scale; the
   row they name, `correction::tests::forced`, now coarsens the target.
   A reviewer re-ran the same 21 cells on this head with each rule
   built: **the rule meshes 14, the centroid 9, the longest side 10; the
   rule meshes every cell either other meshes; δ 1e-2 × 3 meshes under
   the rule in 4 rounds (no `FoldedTriangle`), the centroid in 5; δ 1e-2
   × 4, 5, 6, 8 are one capped lattice (4 rounds each), so four cells
   are one.** Re-take the grid yourself on this head through the seam
   the row names, and write what YOU measure in all four places: "a
   wash", "each mesh bodies the other refuses, about as many" and "the
   longest meshes fewer" go. The tracker row keeps its id; its body says
   what is and is not shown (forced cells only; no natural face reads
   the difference), and if your numbers agree with the reviewer's its
   question is narrower than its title, which the body says.
   Also in that doc: "the side chosen is the one whose split lowers the
   reading" states an effect no measurement shows. Measure it or cut it.
2. **`correction::MAX_CORRECTION_ROUNDS`' doc**: "the forced rows hold
   what theirs take … one of them ends exactly at the budget". Logged:
   the chart lane's forced rows take 3 and 4, the one-cell row 4, the
   rectangle row at most 3; each asserts `1..=6`; none ends at 6 (the
   only face at 6 is the spline sliver row, which refuses). Say what is
   true: what the rows take, and what 6 is (a margin over a measured 4,
   or whatever it is).
3. **The PR body's traced row** (`spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds`):
   "3 with six fold rounds … all mesh" is wrong. Of the sphere meshings,
   18 take no rebuild, 3 mesh after four fold rounds, and 3 REFUSE
   `FoldedTriangle` at six (faces 6v1 / 4v3, worst 0.9523 δ, no
   correction round on any sphere meshing). The row pins those refusals.
4. **The volume family is a family.** The family row's 2026-12-05 line
   and the snowman row's doc present the lat 68° δ 0.1 cell as one cell.
   A reviewer's scan, 17 three- and two-face caps × 8 δ = 136 cells,
   head against main: every cell closed and positive on both, none
   refused; under half the volume 48 on head against 32 on main; 16
   cells fall from ≥ 0.5 on main to < 0.5 on head, none rise, and all
   16 have h < δ (lat 55°/az 300° δ 0.1: 0.616 → 0.034; lat 69° δ 0.1:
   0.620 → 0.168). Re-take enough of it to stand behind the sentence
   (the 16 need not all be yours; say whose numbers are whose), and
   write the family: sizing at δ halves the triangles and a cap lower
   than δ can lose most of its volume, which the certificate allows.
   R-A's mechanism for the row's own cell (empty split list; the same
   mesh under the chart-midpoint mutant) stands and both reviewers
   confirmed it.
5. **The PR body, three stale passages**: "Pins moved", the
   `rowless_cylinders` bullet, still describes six cells taking the
   correction (two notches 2, comb 10, bars 10 and 8), against its own
   integration section's four and `BEYOND_THE_BOUNDARY`; the forced
   row's bullet still says "the fold and shared-side budget"; the
   neighbours' table is the one taken on `1cfa09180c` (re-take it or
   head it with its tree). The mutant line "counted against the fold
   budget: 1 row" names which mutant it is (the one that GATES the
   correction on the fold count; see item 7).
6. **"Searched".** `curved.rs` (the two refusal arms) and `correction`'s
   module doc say a search found no valid body reaching the arms. The
   245 cells are a grid of forced first guesses over seven bodies, not a
   search aimed at the arms. Say that. (R-C stands: both arms stay
   typed refusals. A reviewer's 715 further cells agree and add nothing
   adversarial.)

## Rows

7. **The order of the two cures is held by no row.** Three mutants
   survive all of `mesh`: (a) `rounds.folds += 1` beside
   `rounds.corrections += 1` in `TrimmedFace::attempt` (a correction
   that also spends the fold count); (b) a fold at the fold budget's end
   tries a correction first; (c) the correction arm moved ahead of the
   fold arm. The forced row's own-budget assertion shows a correction
   does not NEED fold budget, not that it does not spend it. Each of the
   three is visible only on a face that takes BOTH cures, and no face in
   `mesh` or in the five `sweep` files the reviewers ran does.
   - Look for one: over your forced cells (and the reviewers' bodies:
     cone wrap cap, one-face ball, ball, donut, sphere bands, wrap
     caps), with a trace of fold and correction rounds per face, is
     there a face that takes a fold round and a correction round? Give
     it an honest time box (an hour).
   - If there is: it is a row, pinning both counts and the order, and
     the three mutants are re-run against it and listed.
   - If there is not: do NOT build a seam into the code for it. The
     paragraph "The order of the two cures" says in one sentence that no
     face is known to take both and that no row holds the order; the PR
     body's mutant table lists the three as surviving, with that reason.
8. **The half-percent fit is half replaced.** `bisector_nodes::assert_volume`
   now reads `mesh::validate::check_volume` at δ·A; `bisector_nodes::mesh_agrees`
   and the slanted-bores loop still assert `5e-3 * v`. One class, one
   reading: move both to `check_volume`, run every row of the file they
   feed, and report any row whose volume does not hold at δ·A as a
   finding (do not loosen to make it pass). Three of that file's slow
   rows are red on main (Boolean refusals, annotated on the PR); say
   which rows your change can and cannot be seen on. If one of the two
   sites has a reason to differ, say it at the site instead.

## Comments

9. **Unguarded counts and history at claim sites** (the last pass's item
   L, again): `curved.rs` "245 cells, 154 of them corrected" and "with
   the old silent skip in its place"; `correction.rs` "a search of 245
   cells"; the snowman doc's 0.673–0.858, 0.658 / 0.582 / 0.582, 0.238 /
   0.244 where the row does not assert them; the strutted cap's "about
   two cells in three"; `trimmed.rs` "is no cure of this loop any more".
   A number a row asserts may be restated beside the row; any other
   count and every sentence about what the code used to do goes to the
   PR body or the tracker row. Sweep the diff for the shape (a bare
   count of cells or a ratio in a `//` or `///` line; "any more", "used
   to", "old", "retired") and list the hits with their disposition.

## Not asked

- No change to the rule, the refusal arms, the cure order or any budget.
- The three `bisector_nodes` reds on hosted CI are main's; leave them.
- No state-sync or tracker status changes (mine, last).

## Report

One message: head, what each item became (one line each), the grid of
item 1, the outcome of item 7's search, any row item 8 moved, the sweep
list of item 9, what ran on which tree, and the PR body's changed
passages verbatim (as messages if you cannot push `tesslane/certdec-pr-body`).
