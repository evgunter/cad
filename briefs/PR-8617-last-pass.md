# PR 8617 — last pass, after the delta read

The delta read of `16f3ab8d65b` is in: **APPROVE, no MAJOR.** Held by the reviewer's own runs:
33,460 reads of the through-axis pole triangle over axes, origins, radii, latitudes and windings,
none passing (largest dot 0.103 of the bound; with the bound at zero 9,941 pass); old-head against
new-head binaries byte-identical over 1,929 (body, δ) rows; 470 translated rows unchanged; the
bound ×1e3 reds no mesh row. What is left is small. Same branch, same discipline, one push.
**Bound: 30 minutes of work.** If an item will not fit, say so and leave it; do not grow it.

1. **A wrong citation the fix pass wrote** (MINOR). The thin-tube row's doc in `trimmed.rs` says
   the meshes' closure "is the public-door row's (`review_m2_pr6_errors`)". That file has no such
   row; the row is `crates/sweep/tests/a_thin_tube_cut_by_a_brick_meshes.rs`. Fix it, and check
   every other citation the fix pass wrote names something that exists (say how you checked).
2. **The filed item says more than was measured, and the reviewer measured more.** In
   `work/tesslane/a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta.md`: "why the
   fold cure does not end" assumes the refusal is the cure's budget. Add, as the reviewer's trace
   on `16f3ab8d65b` and not re-taken by you unless you re-take it: 56 fold reads precede each
   refusal; the flagged triangles face away at all three corners by −0.70 to −0.98 normalized
   (for instance −0.74, −0.74, −0.97 and −0.80, −0.98, −0.77), some at two corners with the third
   near +0.006. They are inverted in fact, not ties and not a corner misread. The open question
   becomes why the lattice lays inverted triangles on that face at δ six times the tube radius
   and over.
3. **Whether a singular point has a normal is the chart's fact, not a point's** (the reviewer's
   D2, and your own UNSURE). `AnalyticRow::folded` searches for the nearest singular point per
   flagged corner to read a bool that is the same on every singular point of a chart (both poles
   of a sphere true, both apexes of a spindle false, a cone's one apex false); choosing the
   farthest changes no row. One fact on the row, no search, `SingularPoint::normal` gone. If a
   chart exists whose singular points differ, stop and tell me which, and keep the lookup.
4. **Two loops no mutant reds** (D3, D5). The pole row's final-mesh loops ("no corner inside the
   bound", "no through-axis triangle", with two bare `1e-9` thresholds) assert with the lane's
   own bound what the lane's read already enforced; the tie triangles were never in the final
   mesh under the old read either. Name the mutant that reds each, or delete them
   (`docs/prompts/implementer-discipline.md`: an assertion no runtime value makes false is
   documentation, and deleting it is the repair). The direct read and the refusal stay.
5. **The third oracle** (D4, a half-fix by the class rule). `assert_cylinder_outward` in
   `crates/mesh/tests/m5_pr11_trimmed.rs` still judges at the flat centroid's radial. Read
   corners there too. Then the sweep the first two should have had: say the pattern you searched
   for a test oracle that reads a normal at a centroid, list the hits and what each got, and say
   what the pattern could not match.
6. **Two sentences.** (a) "rounds the corners off the meridian plane, to ±2.5·10⁻¹⁷": 2.5e-17 is
   the row's dot, not the corners' offset (the reviewer traced −3.6e-17 and +1.2e-17 on the
   lattice's corners). Say what the number is. (b) One sentence in `validate::folded`'s doc, at
   the claim site: the bound is the triangle normal's rounding, which the dot inherits; it does
   not carry the outward normal's own rounding, about |n|·ε·scale/ρ at local radius ρ, which
   exceeds the bound only where the triangle's height is more than 8ρ; no tie has been built
   there. BY-INSPECTION, the reviewer's; write it as a stated limit, not as a proof.
7. **The round count** (D8). The 1.25× check pins a round count of exactly 1 where its subject is
   "the correction ran": assert at least one round.
8. **Optional, your call, one line in the report either way** (D6): `normal_rounding` returns two
   factors that every reader but `resolved_normal` multiplies at once; if a one-line helper
   removes the three spellings of the product without a second home for the bound, take it.

Not taken: nothing. The reviewer's note that `SingularPoint::normal` on a sphere has no
observable effect is already stated in the doc and stays stated.

## Verification and report

Run `mesh`'s suite with the slow set and the new sweep row locally before you push (item 3
reaches `src`); push once; then poll the hosted run in the foreground. Report to the
orchestrator with `send_message` (`session_id` `session_01BJC3B1cF4p5C8uaoTcK91p`), ≤40 lines, as
soon as the local run is green and the push is made, WITHOUT waiting for hosted CI: the head,
per item done or not and why, what the local run was, any pinned number that moved. Then keep
polling and send one line when `gate ok` concludes. Unit 6 waits on this merge.
