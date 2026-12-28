# Review of 7e9e64552f7..91f5fd90de0 (the fixes to D, E, F)
**APPROVE WITH FIXES.** D4's mend holds and no count is wrong. Two fixes: D1's rows never reach D1's code (T1), and a tracker heading says too much (T2).

Paths are under `crates/`. Own cargo target directory. Probes and logs: `probes-d/d3/`.
**1. The second form of the discriminant: an identity, and it encloses.** Read and seen. With `u` from the ruling to the apex, both forms are
`4|v|^2 r^2 - 4|u x v|^2` square to the axis, in any pose; where the ruling runs along the axis both are 0. The elliptic wall is the same after the
shrink. Seen: 16 kinds of pose (apex near, 40x and 1e5x far, inside, on the axis; ruling along the axis and 1e-7 off it; round, and ratios to 40),
960 000 cells, 4.8 million samples: 0 outside the second form, 0 outside the met reading, the two forms never disjoint.
**2. No count changes.** Seen, against my own root counts.

| cones, poses | wall | refused before | refused now | counts unlike mine |
|---|---|---|---|---|
| 1e-9, seed 1, 300 | elliptic | 28 + 10 out of budget | 7 + 10 | 0 |
| 1e-9, seed 1, 300 | round | 7 + 10 | 0 + 10 | 0 |
| 1e-9, seed 9, 1500 | elliptic / round | not run | 17 + 55 / 4 + 51 | 0 / 0 |
| hard places, 250 at 1e-9, 1e-6, 1.37e-12 | elliptic | not run | 90, 102, 105 | 0 |
| the same | round | not run | 77, 100, 87 | 0 |

- **Round, 17 to 10:** the seven that went are truly clear, and are counted as I count them. The ten left all have the apex near the wall.
- **1e-6:** the only counts unlike mine are at an apex within the band of the wall, told as a node or a touch, as before.
- **Hard places:** apex 1e3 to 1e5 away, apex on the axis, a ruling along the axis or all but. About 50 to 98 of the 250 refuse as pinched there.

**3. Time: holds.** The 300 elliptic poses take 7.8 s beside a build of mine, 409 s before. The round twins take 4.0 s, 3.7 s before.
**4. D1, the capability: holds where the cut is clear, and refuses like the round post where it is not.** Seen.
- With the ball's middle 0.1 off the wall (radius 0.15), inside or outside, and the pole along the wall, the ball is cut in. 18 poses drawn so, each in
  four operations, at ratios 1.1 and 6: every volume is within 5e-13 of my slices. Without the change half or more of such poses refuse.
- **With the ball's middle on the wall, the pose I filed as D1 still refuses.** It now says `Sphere(CutIn)` undecided, with a margin read from -0.062 to
  0.064: `InteriorCutRead::LoopHalf` reads a box of the tube, and the box is wider than the loop's distance from the pole. The upright post refuses
  the same poses in the same numbers (1 of 40 poles spread evenly; 5 of 12 at 0.05 outside; 10 of 12 at 0.05 inside). So this is parity, and not a full mend.
- Elsewhere (seam, near an end, ratios to 6, post and bore, at 1e-6; 840 post and 560 bore operations): 0 wrong, 0 panics, 0 invalid. At 1e-5 from an
  end nearly all refuse, upright too. At slope 6 one pose near an end refuses in all four as `ResultInvalid` (`AzimuthPeriodExceeded`), loudly.

**5. E3, the three guards: the argument is right.** Read: a cut is made only where the section is decided off the wall, a piece gives a root only where it is
monotone, and an odd or too high count is `ImpossibleCount` (`geom-brep/src/half_angle.rs:1684`). Seen: 8000 poses at each of three eps, tilted
inside the band: 0 wrong, 0 odd.

**6. The eight faults: each turns its named row red.** Seen, 64 lib and 59 test rows, all green unplanted. Dropping the second form is red too
(`a_far_apex_costs_a_thin_wall_no_cells`). d2's R1 (the slope of a cone's rulings) is still green here; the next range answers it.

## MAJOR
**T1. D1's two rows pass with D1's change taken out.** Seen. `sweep/tests/a_ball_and_a_ring_cross_a_leaned_post.rs:90-126`. I took the elliptic wall out of
`section_pass_takes` (`topo/src/boolean/ops.rs:2959`), and separately out of `interior_cuts::cut_in`: both rows stay green each time, and all 24 poses
build. At each of the 12 turns the ball's seam meets the wall. The seam runs from pole to pole, so it misses the wall only where the pole is all but along
it, which no turn here is. The row's comment says that some turns cut in and that both mutants are red: neither is so. The deleted
`the_extent_scan_asks_an_elliptic_wall_whether_the_ball_is_clear` was the last row on that arm, so nothing holds it now.
Fix: move the ball's middle 0.1 off the wall and turn the pole in the wall's tangent plane (`rd_cut_in_rate` in `probes-d/d3/rdc.rs`: 6 of 12 poles
outside and 10 of 12 inside then need the change, and all build). File the refusal at a middle on the wall, for both walls; I found no row for it.

## MINOR
**T2. "Away from any touch a cone refuses neither wall" is not so.** Seen. `work/lathe/an-elliptic-cylinder-has-no-section-with-a-curved-surface.md:60`. It is true
of its 300 poses at 1e-9. Of 1500 others at 1e-9, five elliptic poses with every margin over 1e4 eps refuse (ratios 3, 8 and three at 40; seed 9, poses 211,
394, 432, 563, 804), and no round one. At 1.37e-12, of 300, at least 12 clear elliptic and 5 clear round poses refuse. Fix: say what was drawn.

## Style
- **S1 (Q3, sure).** T1: the mutants in the comment were not run on the poses as they ended up.
- **S2 (Q4, sure).** The comments corrected for D1's class (`ops.rs`, `interior_cuts.rs`, `reduce.rs`, `slit.rs`) are true. I found no stale one left in
  `topo/src/boolean`. Q1, Q2, Q5-Q8: nothing.

## Not checked
The body runs at 1e-9 beyond the repo's rows and 36 of my own poses, and any at 1.37e-12. The two new P1 tracker rows were read, not rerun.
