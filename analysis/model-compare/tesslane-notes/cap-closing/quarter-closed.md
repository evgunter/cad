
## Closed (2026-12-07, PR 8686)

Closed by `the-angular-cap-is-a-width-off-the-round-fractions-of-a-turn`, the second option above: the cap is 9/64 of a turn (`sizing::MAX_ANGULAR_TURNS`, applied once in `sizing::turn_step`), so a quarter, a half and a whole turn sit a ninth of a piece or more from a count's edge and count 2, 4 and 8 whatever their last bits. No ε entered.

The table's two builds are PROFILE's unmerged tree (PR 7454) and were not re-measured; no door on main stores π/2 + 5 ulp. What main does store is π/2 + 1 ulp, on the boss's seam and the cut donut's tube arcs of `a_rim_corner_is_the_lifts`: 3 chords at π/4 against the face's one row, 2 now. `sizing::tests::a_whole_eighth_of_a_turn_counts_alike_however_it_was_read` holds the count on windows up to four ulps and 1e-9 either side.
