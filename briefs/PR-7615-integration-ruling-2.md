# PR 7615 — integration ruling 2: the latitude-68 cell (2026-12-05 03:10Z)

You stopped rightly. Ruling on
`snowman::a_cap_thinner_than_delta_encloses_its_volume`, the cell
lat 68°, az 0°, h 0.03, δ 0.1 (0.6576 on join-split alone; 0.2437 on
the integrated tree, foot and mutant alike).

## What it is

Not a defect of either unit. A three-face cap thinner than δ that
meshes closed and positive is the open family row
`work/tesslane/a-thin-cap-clipped-by-a-third-face-meshes-nearly-flat.md`
(P2), under `crates/mesh/README.md`'s decided text: δ does not bound
volume. On join-split alone this cell held its volume because of
where sizing at half δ put points; at δ it joins the family. The
mutant is still caught: both latitude-70 cells refuse
`FoldedTriangle` under it on the integrated tree.

## Do, in this order

1. **Check the mechanism before writing it.** Read the join's split
   list (`mesh::join::census`) for this cap at δ 0.1 on the
   integrated tree. Expected: the join splits nothing there, and the
   reason is nameable (which sphere triangles take a corner off the
   circle, as the latitude-45 cell's do). If the join DOES split
   sides on this cap and it still encloses 0.24, stop and send me
   the split list: that is a different finding.

2. **Look for the cell's witness again**, same cap (lat 68°, az 0°,
   h 0.03), at δ 0.05 and 0.03, foot against the midpoint mutant. A δ
   where the foot meshes within the band [0.5, 1] and the mutant
   refuses `FoldedTriangle` becomes the third witness cell. If
   neither separates, the witnesses are the two latitude-70 cells and
   the doc says two. Do not search further than those two δ.

3. **The δ 0.1 cell stays in the row**, moved beside the latitude-45
   cell: a closed manifold of positive volume, and no more, citing
   the family row. Its share is not pinned.

4. **True the row's doc** to the integrated tree, present tense:
   which cells witness the foot, which are held to positive volume,
   and the measured margins of the 30 two-face cells (you read 0.6732
   to 0.858 at ε 1e-9; the doc says the margins hold at the default
   ε, 1e-6 and 1e-12 alike, so read them at all three before writing
   that, or write only the ε you read).

5. **The family row takes one evidence line**: this cell, 0.6576 at
   half-δ sizing against 0.2437 at δ, with the mechanism item 1
   found.

6. These edits are this PR's (your branch, on the merge), not
   join-split's: on join-split alone the row is right as it stands.
   The PR body's section on that unit's rows says what moved and why,
   with the table you sent.

## Your question on +413,416

It is the pair trigger's added triangles on
`spheres_crossing_off_every_edge` as that unit measured it, on three
thin-lens rows: `a_circle_beside_a_pole_builds_though_the_mesher_refuses_it`,
`a_trimmed_face_cut_beside_its_pole_builds`, and one it named only as
"a_ball_near_tangency…" (the module has
`a_ball_near_tangency_builds_at_the_default_band` and
`a_large_ball_near_external_tangency_is_pinned`). Your module total
(3,069,418 → 1,927,020) and the three rows you gave answer what I
asked: the trigger's cost falls under sizing at δ. Add
`a_ball_near_tangency_builds_at_the_default_band`'s pair of numbers
if it is one `tessellate` sum away; nothing more.

## Everything else in your report

Taken: the 51% does not stand (49 of 1,087 natural faces, 4.5%, most
rounds 3); the spur scan unchanged; the (b) pins as listed, goldens
unmoved. Carry on with the `CORRECTED` table, the fold digest at
three ε and the bisector rows' sampled distance, then the pre-push
list and ONE push.

Confirm receipt in one line.
