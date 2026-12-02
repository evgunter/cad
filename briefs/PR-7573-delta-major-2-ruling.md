# PR 7573, the three-face family: the ruling on your H1 / H2 table, and one more measurement

Confirm receipt in one line (this file and `briefs/PR-7573-delta-fix-list.md`, 16 items, which you have not had yet: read it after this one). Your table is read in full.

## Ruled on what was measured

- **H2 is out.** It is the head on every cell of the family and fires once in `mesh`: it does not reach the shape.
- **H1 as measured does not land.** It cures the family (least ratio to the body 0.197, the base's own) and the class (least 0.782, none under half), and its price is +160% plane triangles (+4.1% of `mesh`), eleven more red rows, and a body that meshes on the head refusing `UnresolvedWinding` under it. That fails the condition the pair trigger landed on (under about 1%) and moves bands it has no reason to move.
- **Stop the H1 and H2 `sweep` overhead runs**: neither can land as measured. Keep the head baselines.

## What your table shows, and the measurement it asks for

By your own numbers every gain is on a curved face and every cost is on a plane: over `mesh`, H1 adds +160% to planes, 32 triangles to NURBS faces, and nothing to torus, sphere, cylinder, spindle or cone; on the family, planes +121.6% and spheres +0.2%; "a plane split cannot move volume, because a plane piece lies in its triangle"; the one outcome flip is a plane-cap piece. A split whose point is the side's own midpoint cannot move the mesh, so there is no reason for the census to make one on an inside side nobody shares.

So measure H1 where it can do something, in two forms, on the quick probes first:

- **V1**: the head, plus H1 on a face whose surface is not a plane (an inside side of a curved F, both ends chord points F shares with one G, split at the foot). The pair trigger stays as it is.
- **V2**: H1 on curved faces INSTEAD of the pair trigger: the trigger's curved half is contained in it (three corners all F–G points gives each side two such ends), and its plane half goes. The shared-side rule itself (a side two patches both make) is untouched in both.

For each, the family (your 1,968 cells), the 636-cell class and the bored ball, against the base, the head and H1: the same columns as your table. Then choose by this, without coming back to me unless a line of it fails:

1. A form passes the quick probes if: no cell refused, flat or non-positive where the base is positive; on the family no cell under 0.05 of the body's where the base has none, and the least ratio to the body not under the base's own least; on the class nothing under half of the base; no refusal from `held` on a new piece.
2. If V2 passes, V2 is the candidate (one rule in the place of two). If only V1 passes, V1. If neither does, stop and send me the table: the family then goes to the owner with these numbers.
3. For the candidate only: the overhead over `mesh` and `sweep`'s meshing modules against the head with no trigger, by surface kind, and every row that moves. It lands if the overhead is under about 1%, no body anywhere flips between meshing and refusing against the head, and every red is a pin of bytes or counts on a body it has reason to move (a body with two faces within δ, or a face whose patch was boundary points alone). Any flip, or a red on a body with no such face, comes to me before anything is re-pinned.
4. If it lands: the rule's doc at `join::census` says what it is and why a plane is exempt (the split's point is the side's midpoint: nothing moves); `join::tests::the_pair_trigger_splits_where_both_faces_lay_only_shared_points` is rewritten to the rule that landed, with a case each way; the cap row's three-face cell asserts what is now true of it (item 7 of the fix list); the PR body's sentences on the three-face cap (item 10) say the family, the reviewer's numbers, H1's price and what landed.

The bored ball has no truth to compare with, as you say: for it, report what moves and by how much, and whether any cell that is positive on the head goes non-positive.

## The seven cells outside both (yours to trace now, before the overhead runs)

`box0.2 h0.03 lat76 az90` at δ 0.1 to 1e9, and lat 70 and −70 az 90 at δ 0.1: head and H1 identical, the sphere patch 2,216 triangles against the base's 2,220 (38 against 44), and the volume 0.434 of the base's. A patch four triangles short does not lose half a body's volume by its count. Trace it: which mechanism of the unit changes that patch against the base (the fold cure's rounds, the foot, a split the shared-side rule makes), which triangles differ, and where the volume goes. Send me that as soon as you have it; it is a (c) until shown otherwise.

## Order

This file's measurement and the trace first (the rule has to be settled before any pin is re-cut), then the delta-fix list and the integration as one pass, one push. Major-1's marker stays as you have it.
