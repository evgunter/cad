# MEASUREMENT ONLY — sphere-corner review A (frozen head 01258e6d80)

Census door (TMP_GATE, ported from embedchart/remeasure-main-a) on the 461
sweep::all tests naming sphere/ball/lune/lens, dev opt-level 1, --nocapture,
300 s each: head (01258e6d80 + door) vs base (merge-base f3090c1ec + door).
14,450 asks at head. Crosses: 6 at both, same tests. Same 2 failures and 6
timeouts at both (not this diff). Verdicts moved, Refused -> Embedded only:
a_pierce_ring_beside_a_sphere_island_stays_outside (7),
a_hemisphere_base_and_a_brick_bottom_are_cut_alike_in_either_order (6),
a_bar_through_a_ball_builds_under_every_boolean (6), plus the PR's own lune
row (new). Nothing moved to or from Crosses.

Mutants (topo --lib injective::, 258 rows incl. probes): mutants.txt.
M5 (azimuth shifted by turns the wrong way) survives the PR's rows; red only
on review_a_meridian_corner_across_the_azimuth_cut (by refusal, Local).
