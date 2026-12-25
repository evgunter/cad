Part 1, on `175d14e5763`: the tables hold, and two of the author's own rows are red

**No wrong answer on any wall in these tables, and no ring pose is refused as stale. But two rows of `a_loop_round_its_wall_bounds_no_chart_region.rs` fail, before any pair is read.** My tree is the head plus one re-export in `test_support` and my own test files.

## The two red rows · DEMONSTRATED (3 runs of 3) · sure

- `a_pair_on_a_stepped_cone_with_no_seam_refuses_by_its_loop`
- `a_pair_on_a_wall_with_level_rims_refuses_by_its_loop`

Both panic in `less`: "the cut leaves a body: `Err(GermSectionOpenConic { a_kind: Plane, b_kind: Cone, conic: Hyperbola })`". By inspection the cut is `pad(&frustum())`: the block's sides at x = ±0.2 miss the cone's axis, so they meet the cone in hyperbolas, which `subtract` refuses. A pad whose sides are planes through the axis would do; my cone tables cut that way. The other three rows of the file pass.

## My tables, on the new gate

| wall | pairs that share | wrong `Empty` before | wrong `Empty` now | `SeamBranch` or `LoopWinds` now |
| --- | --- | --- | --- | --- |
| cylinder with a seam | 5265 | 0 | 0 | 869 |
| cone with a seam | 5265 | 792 | 0 | 2537 |
| torus belly | 5265 | 516 | 0 | 2073 |
| sphere zone | 5265 | 388 | 0 | 2041 |
| whole torus | 4193 | 144 | 0 | 1459 |
| ball with its poles | 5116 | 88 | 0 | 168 |
| cone to its apex | 5116 | 96 | 0 | 192 |
| drum with no seam | 3913 | 0 | 0 | 3445 |
| cone band with no seam | 3913 | 114 | 0 | 3581 |

- No wrong `PositiveArea` on any of them. The offset cuts and the one-record rows are clean too.
- **Ring in its cavity:** 432 poses, 0 wrong `Empty`, 0 records refused as stale. In 426 of the 432 no sharing pair is read any more; each refuses.
- **81 truly apart pairs now refuse as `SeamBranch`**, 75 and 6, as the author says.

**The two rows that panic are not the 88 and the 96.** Those counts come from `a3_` (ball) and `a4_` (cone to its apex), whose bodies finish, and both are in the table. The panicking rows are `b_cone_with_its_apex` and `b_sphere_with_its_pole`. They are leftovers of mine: `finish` refuses the fixture (`ChartSingularityNotAVertex`), and they never read a pair in any run. I will remove them.

**Not finished yet:** the closed spline wall with many trims is still running. Its short form (25 pairs) refuses every time, before the seam gate is reached.

**The `c_` cause is not closed by this gate.** A rest against a patch elsewhere still reads `Empty` in 338 of 355, and against a patch inside its hole `PositiveArea` in 378 of 402. The full table comes with parts 2 and 3.
