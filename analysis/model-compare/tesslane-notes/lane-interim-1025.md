unit 6 fix list, interim. Lift-read merged into tesslane/rectangle-faces (ff, 9cc85e7b82); head now f8fe404fd2.

F1, done:
- 802e57aa16 pins the boss sphere at 26 and the cut donut's torus faces at [46,46] (δ 0.3) and [34,34] (δ 1). The row goes red, 40 vs 26, with the old image-end read; that pin is what guards "the lift stores π/2".
- nu site PROBED, and the dust is REACHABLE on the head. Over the mesh suite, chart-lane windows sitting 1e-14 to 7e-12 above a whole number of steps:
  · cone faces: reach_probes::a_cone_sliver_between_two_plane_faces_meshes_manifold (u π+3e-13); a_quarter_turn_needle_funnel (u π/2+1.3e-14);
  · cylinders: quadric_pair_sections::a_ball_and_a_rod_against_a_donut…, two_rods_crossing…, reach_probes::crossing_rods… (harmless: a cylinder lays no row, so its columns place no node).
- Cause, measured on the funnel: the corner is a joint between a column (U = π/2, stored exactly) and an image on NO coordinate line. Lift::joint_point's "elsewhere" arm returns the unheld image's entry, u = 1.5707963267949097, while the column's exit reads π/2. The cone sliver's 2.2e-13 is the same: unheld section ends.
- What the lift lacks: at a held/unheld joint it does not take the held coordinate from the held line. That is a topo change and the [one-way.places] wording, so I have NOT built it. Yours to place, or the angular-cap unit's (it is a stored-span knife edge from the lane's side).

F2, decided by measurement on the lift-read head; the rule STAYS:
- Off: thin lemons (Full, Partial(π+0.5), Partial(2π−0.05); bulge 0.02 and 0.002) refuse PastPole at every δ from 3 to 0.001. Sweep's 28 football/horn/lemon rows all pass with it off.
- The point it computes is the pole's row v. The lift cannot answer it: no chart row is stored at a singular point, and a pole between two images that hold u is joint_point's "image's end" case. Making the lift answer it needs a held line for a singular row: a new [one-way.places] case, so I STOPPED there.
- f8fe404fd2: its doc says this, plus a default-ε mesh row a_thin_lemons_poles_are_its_rows (whole and π+0.5, both bulges, δ 0.3 and 0.01, check_mesh).
- The nearest-copy rule stays (the horn cusp at −π; your reviewer's 288 refusals).
- one_location_per_branch: sibling not yet checked; it comes with F3+.

F5/F6/F7, done in 06be2379c4:
- walkable takes the singular set face_polygon decided (no second apex read; chart_table::at_a_pole removed; no Err arm, and the doc cites finish's ChartSingularityNotAVertex for sides through the apex).
- straight_sides is one map from the lift's image forms over every loop, read by the walk and the cone development; carried_by_a_line is gone; a missing edge is unreachable!.
- K streams: frustum 36→24 apex decisions (0xfcf5_7c8b_d30c_31ed) and cone run 0x606d_0baf_f125_26f7; their bytes do not move.
Continuing F3, F4, F8–F21.
