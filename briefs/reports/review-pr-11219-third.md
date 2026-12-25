THIRD LOOK AT PR 11219

Head bd1109c3a8c. **Verdict: APPROVE-WITH-FIXES.** I found no way past the new rule, and both silent wrong answers I reported are closed. The one fix owed is a test row (below). z is the band's zero.

**1. Undecided heights in the mixed row: could not break it.** By reading, your argument holds: for any t strictly between z and Kz, the lines are under t, then one of any signs, then over t, so the sign changes once at most along the channel. Positive weights keep that.
- 61,940 single cells read High at ε 1e-9 and 1e-6 (degree up to 6 × 5, weights down to 1e-4, any sides), 43,012 of them with undecided heights. No point under z climbs past z on its way to an `End`.
- The check has teeth: with two mixed rows allowed it finds 427 bad cells in 20 s, and with Zero rows allowed from a side that is no end, 24.

**2. The promise holds on every random wall**, at all three ε.
- **Curves:** 55,780 clear, 54,448 of them in band somewhere. The way to an end never passes z.
- **Whole charts:** 10,488 clear, 9,027 in band, 481 with one channel High and the other going Down. The way to the rim is 1.008 z at most. In 7,408 of them the rim's own edges clear too, and from every point in band there is a way to a corner in band, or to a level side taken as on record, within z.
- **Charts cut by a window**, cut as `inside_rises` cuts them: 13,569 clear, 3,986 in band, 175 with the channels disagreeing. The way to the window's rim never passes z.
- **Limits:** heights are sampled on grids. These charts hardly press the *Down* way: its two guards (`sign(fall)` and the far side) can each be switched off with no chart going bad in 20 s. Those two rest on the argument and on your rows.

**3. The bodies.** The degree-5 rim is refused at all three ε (3 findings left with the corner on record). The rational prism is refused at 1e-9 and 1.37e-12, and stands down at 1e-6. All eleven rows I ran of `a_touch_on_record_clears_no_more_of_its_wall.rs` pass at 1e-9, the skinned and the slow spline row among them; at 1e-6 and 1.37e-12 all but the slow spline row were run, and pass.

**Mutants** on `stands_on_rows` (16 rows, green at three ε unmutated):
- Killed: both allowance mutants (the fall not read against the band, 2 rows; `least` without the fall, 1 row), the far side not asked, more than one mixed line, Zero lines from a side that is no end, and the lowest height not read.
- **Survives:** `sign(fall) == Zero` taken out. That guard is what keeps the climb under one zero where the end is high. NOTE; a cell with a high end and a fall of a few zeros would hold it.

**Fix owed (MINOR, DEMONSTRATED, sure).** `a_spline_wall_is_read_inside_and_along_its_edges` is red at ε 1e-6, at its line 441: it asks that the keel is clear of a plane 1e-6 below it, which is one zero there. The distance has to follow ε. The other five rows of that file pass at all three ε, so finding 2 of my second look is mended.

**Two small things.** The doc of `rises` has a line that runs far past the margin ("then Positive to the far side ([`stops`]) …"). The new refusal of a spline that leaves the plate very level (`0.3·u⁴` over 80 cells) is in the module doc; it belongs in the PR body as well, if it is not there.

**Not run:** the `topo` and `sweep` suites, `editor-core`, `pncad`, clippy, `Sym`. The change to `confirm_patch` in `census.rs` I read and did not test. My tree carried counters, doors and mutant switches, inert when unset. Nothing new on my branch.
