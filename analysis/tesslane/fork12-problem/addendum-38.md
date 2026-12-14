# Fork 12 — addendum 38: the count on the other axis (2026-12-14)

The same for both of you. Both yes to addendum 37; that sentence
stands. The lane's count on the other axis is in, at the foot word for
word, unchecked by me. One of you called it the one result that could
reopen the scope, so it comes to you before the clearance run (which
the lane now has first; it had not reached my earlier asks).

## What the lane reports, in short

On the test set, on today's main, with no arm on the other axis:

- 204 edges of lattice faces hold the angle fixed over a nonzero span:
  49 straight (41 cylinder and 8 cone rulings) and **155 curved** (103
  sphere, 46 torus, 6 spindle), on 114 faces. Most of the curved ones
  are a sphere's or a torus's seam meridian; the rest are section
  meridians and the sides of cut wedges.
- A face's rows read no edge and no chord point. The count runs the
  other way: the chord pass gives such an edge at least as many chords
  as the rows' step asks.
- On 139 of the 155 the interior chord points and the rows in the
  edge's span are equal in number (both read the same step). On 65
  every interior chord point lies on a row, bit for bit, by
  arithmetic. On 27 the span holds rows and no chord point is on one.
- The test set passes on main (423 of 424, the red one unrelated), so
  none of these faces refuses today. Whether any takes a fold or
  correction round today is NOT in this report; the lane is asked.

## What I ask

1. Does this reopen the scope? Say what in it, or in the answer still
   owed (rounds on those faces today), would.
2. The bracket in "What was not measured", in your words. Mine, from
   the above, to be completed by the rounds: "⟦114 lattice faces on
   the test set have a curved edge that holds the angle fixed, most of
   them a seam; on 27 of the 155 such edges no chord point stands on a
   row; all of them mesh today⟧".
3. Anything in it for the tracker row on the other axis that you want
   said.

---

## The lane, word for word (the angle-holding edges)

The u-holding edges along v on the ci set (no v-axis arm built). The code question is answered from code; the count needed a log line (probe 88dfc83886, LANE_UEDGE) on main's sizing, ci profile, mesh: 423 of 424 pass, the one red being the_eps_inventory_is_pinned, red on base too.

From code, are the face's rows counted against the edge's chords today? No.
- Rows come from `AnalyticRow::lattice_rows` → `rows_at_steps` (chart_table.rs:456): uniform over the window (v0, v1) at the face's own steps. Its only boundary input is `on_one_meridian`, a floor of one row. It reads no edge and no chord point.
- It is counted the other way round: `chords::tighten` → `rule_sides` → `Side::asked` (chords.rs) counts a u-holding edge's chords against h_v through `along(sv·Δ, hv)`. So the edge carries at least as many chords as the rows' step asks.
- Its chord points are not placed on the rows, and the rows are not placed at its chord points.

Count, with each (test, face, edge) counted once:
- 204 u-holding edges with a nonzero v span on lattice faces: 155 curved and 49 straight;
- by face: 114 curved, 26 straight; 76 tests;
- straight: 41 cylinder and 8 cone (rulings);
- curved: 103 sphere, 46 torus, 6 Spindle (the lemons, the one-face spindle, the near-axis body);
- most of the curved ones are a sphere's or torus's meridian seam over 180° (counted from the polygon, so both seam copies count towards "chords"); the rest are section meridians and cut-wedge sides (cut sphere wedge, ball under a box, pole sections, rim corner).

Do the curved ones' chord points fall on the rows?
- In 139 of the 155, the number of interior chord points equals the number of rows in the edge's span. The counts match because both read the same h_v, not because one reads the other.
- In 65 of the 155, every interior chord point lies on a row, bit-exact: uniform seams whose chord count is a multiple of the row count.
- In 27 of the 155, the span holds rows but no chord point is on one. Examples: survives_chordal_hunt_many_band_dome 2v1 (9 points, 9 rows, 0 on a row); survives_many_segment_dome_wedges (7/7/0); the_valid_seamed_cap (2/2/0); r2_bool_door_near_pole 8v1 (6/6/0); a_ball_under_a_box_face 17v1 (10 points, 11 rows, 0).
- The rest coincide in part. For example the m10r2 sphere seam: 24 points, 24 rows, 10 on a row; a torus seam: 21/21/7.
- Only 4 curved edges have points and no row in their span: every_lane_reads_the_pieces_of_its_split 4v1 (two edges), and a_first_guess_four_times_coarse 4v1 (two edges).

So the v-axis counterpart of the rim question already exists on 155 curved edges. Rows and chord points agree in count but not in place on most of them, and agree in place on 65 only by arithmetic.

Next: the near-threshold slivers (2e-15, 1e-14 and 1e-13 m, with corner dots against validate::normal_bound).
