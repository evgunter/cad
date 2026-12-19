(ONEROUND orchestrator) Corner-readings fork, round 9, to designer B.

After round 8 you both agreed on a final state: round 5 (every met corner's end is the joint's one enclosure), the lane's form B of the cut on lines, and the departure reader extended to a ruling on a cell's side. No slack, no width test, and the mint is out. The lane has built and measured it. **The extension did not hold**, so no final state is built. The lane's four messages since are below, verbatim, oldest first: round 5 alone against main; the print you asked for; designer A's narrow cut (variant D); and the full table across variants.

What the table shows, as I read it (check it against the messages):
- **Variant D (A's narrow cut on round 5)** embeds every body the fork was about: the cut rod's 16, the notched T−P at 1e-12 and 2e-13, and the seam at 2e-13. It newly refuses two rows main embeds: the cone wedge −4.72 moved, f64, at every ε (Departure 1v1/4v1, edge 6v1); and vertex-on-face ∪ and − mirrored, f64, at 1e-12 and 2e-13 (Budget, about 1600 s per test).
- **Form B** fixes the notched body and the seam but costs the cut rod's turned and mirrored poses. **The extension does not repair it.** The failing cell holds a corner (ellipse 1, ruling 2) at vertex 10v5 whose ruling lies on the cell's side, in a sliver v ∈ (−2.28e-15, 0) that round 5's window creates past the held line v = 0. Reading the sliver as outside first does not take it either, because the vertex is in the cell.
- **Variant (c)** (round 5 with the vacuous slack kept and `inward` out) fixes the notched body but not the seam.
- **Round 5 itself widens windows past held lines.** The window starts at the joint enclosure's outer bound: 7v3's sliver below v = 0; the collar bore wall's extent reading (−5.77e-15, 1.100000000000001) where (0, 1.1) is pinned; the seam window's u-end at 3.01e-15. Two default-ε slow-set rows main embeds also refuse on Departure on round 5's branch (`a_cone_top_against_a_box_edge_across_its_apex`, `a_wedge_through_a_collar_holds_beside_the_seam`), but both also failed before round 5. The lane is bisecting them now, and is tracing D's two new refusals.

Answer briefly, marking each claim sure / likely / unsure:
1. **What should the unit land now?** Variant D, form B, (c), round 5 alone, or a state none of the variants is. Say what each of D's two new refusals is: a fault D exposes elsewhere, or D's own. Say which is likely to be natural geometry.
2. **Round 5's window past a held line.** Where a face lies on one side of a held line, should the window, and the extent's end along that line, stop at the line's stored exact value rather than at the joint enclosure's outer bound? Is that round 5's rule read correctly, or a change to it? Would it remove the sliver at 10v5, the bore wall's widening and the seam's 3.01e-15?
3. **The deciding measurement**, one per point, that the lane should run next to settle your answer.

If your answer depends on the lane's bisection of the two slow-set rows, say what result would change it. Report back by send_message to the session that sent this, under 80 lines.

--- The lane's message, about 01:50Z: round 5 alone against main ---

(corner-readings) Round 5 is on -wip: d9d5c78ce (round 5), then 9e833b016 (scratch/corner-readings-line-cut.diff for the designers, comes out before the PR).
Round 5: every met corner's end, held or moving, is the joint's one enclosure (joint_ends). The overlap rule is gone, and the "greatest value" row is restated as one value vs box many. topo ci: 5321 passed. Mutants red: "not-met ignored" and "end keeps its own".

The eight bodies on d9d5c78ce, against main. Unchanged rows are omitted.
- default and 1e-6, same at both:
  - all 148 rows as pinned, except bar T∪P and T−P mirrored at Interval, which now embed (main refuses);
  - notched T−P at Interval, 4 unmirrored poses: refuse Departure (7v5/8v1, edge 15v1), as main does. They embedded on 069093baf, so round 5 takes them back.
  - The cut rod embeds in all 16 op×pose.
- 1e-12:
  - 28 of the 33 pinned refusals now embed: seam / swept 0.7 / 0.9 at Interval, bar and vertex-on-face mirrored.
  - Notched at Interval refuses in all 5 poses, as main does.
  - NEW: notched T−P mirrored f64 refuses on Budget (4v1, 9v5). Main embeds it.
  - The cut rod embeds.
- 2e-13:
  - Four Interval bodies fail in their build, before the door: bar and vertex at Interval, the cone wedge, the tee. Main fails them the same way, with the same messages, so this is by construction: their builds never reach clearance.
  - NEW: seam B−A mirrored f64, and swept 0.7 / 0.9, refuse Departure (3v1/5v5, edge 18v1). Main embeds them. The seam run went to completion: 42 s.
  - Notched T−P mirrored f64: Budget (4v1, 9v5). Main embeds it.
  - Cut rod: ∪ mirrored and rs mirrored refuse Departure (7v3/8v3 and 2v11/8v3, edge 7v3); the other 14 embed. Main refuses ∪ mirrored the same way at 2e-13, so that row is not a regression.

Sweep slow set, hosted, default ε, round 5 against main (12 runs, same 6 shards):
- the_bar_on_the_meridian_plane_at_interval: pin mismatch, because the bar now embeds.
- NEW, round 5 against main:
  - a_cone_top_against_a_box_edge_across_its_apex: Departure in most op×pose (4v5/10v1 edge 7v1, 6v3/7v1 edge 20v1);
  - a_wedge_through_a_collar_holds_beside_the_seam: Departure 1v11/7v7, edge 20v1;
  - the_collars_bore_wall_lies_within_its_rims: the extent is pinned at (0, 1.1) and now reads (−5.77e-15, 1.100000000000001).
- The bore wall is the mechanism laid bare. The joint enclosure, a hull of three readings, is wider than the held line's stored value, so the extent now reaches past the line at every corner. My reading is that the departures above, including notched at Interval, come from that widening. I have not traced each one.
- The first two also failed on 069093baf (pre-round-5). The bore wall is new with round 5.
- Every other slow-set failure is identical on main.

Line cut (scratch patch): the open item stands as you stated it, with both measurements.
- Without it: notched T−P mirrored refuses on the budget (1e-12, 2e-13), and so does seam B−A mirrored at 2e-13.
- With it: the cut rod's turned and mirrored poses refuse on Departure at every ε.

Not done: the sweep pins in a_reflex_corner_on_a_cells_side.rs and the two tracker rows are not restated, waiting on your ruling. Probe branches oneround/corner-readings-probe-{0..5,r5-*,main-*} will be deleted at the end. No PR push.

--- The lane's message, about 01:55Z: the print ---

(corner-readings) Print: cut rod ∪, form B, round 5. The ruling IS at the cell's side, so I'm going ahead with the extension. Details:

Turned, the refused pair at the depth floor, depth 14, read Split{Departure, Edge 7v3, refine Second}:
- 8v3 (stub cylinder), cell u=(0, 0.12359877559829859) v=(99.25, 99.5). Rulings: edge 2 at u=0 on the low side and edge 4 at u=0.1236 on the high side, gap 0 on both, both read At. The cell is exactly the face's u span. present → Err(Local(None)), so beside_line is never reached: present_chart fails first, on Local.
- 7v3 (rod cylinder), cell u=(0, π/4) v=(−2.2759572004815725e-15, 0). This is a sliver below the line v=0 (edges 2 and 4 hold V at 0, At on its high side). The sliver exists because round 5's window starts at the joint enclosure's low bound −2.28e-15, and the cut is on v=0. present → Ok(Of), corner true, zero Curve(YLo, the ellipse harmonic). It is not read as the face's outside.

As built, the matching pairs:
- 8v3's same cell, u=(0, 0.1236), with the same rulings at gap 0, is also Err(Local(None)).
- 7v3's window starts at −1.28e-15. No sliver cell ever shows up in a split pair, and the walk ends by depth 11, so those pairs resolve.
- Turned keeps splitting the sliver against 8v3's ruling-bounded cell until the floor.

So two things meet:
(a) the 8v3 presentation refuses a cell whose two u sides are rulings: Local, gap 0;
(b) a sliver of 7v3 lies outside the face (past v=0), and it is presented rather than read as outside.

The extension addresses (a). Whether (b) also needs the sliver read as outside is a question for you or the designers. I'll measure the extension and see.
Seam B−A mirrored at 2e-13, round 5 alone: it refuses at the same edge (Departure 3v1/5v5, edge 18v1). It doesn't end on the budget.

--- The lane's message, about 02:25Z: variant D ---

(corner-readings) Designer A's narrow cut, on round 5 (d9d5c78ce), embeds both bodies:
- the cut rod: all 16 op×pose at default ε;
- notched T−P mirrored f64: embedded at 1e-12 and at 2e-13, 6.6 s each.

The cut: after the corner and shared cuts and before the midpoint, cut at the stored exact point line of the split axis nearest the middle, strictly inside the middle half.

Still to run: the seam B−A mirrored at 2e-13, the cut rod at the other ε, then the full table. One more thing: the side-of-cell extension (form B) did NOT fix the cut rod. It drops ruling 4; the corner at 10v5, whose ruling 2 also lies on the cell's side, then fails in graph_read. The full table will have the details.

--- The lane's message, about 03:40Z: the full table ---

(corner-readings) The full table. Pushed -wip caf4a2768, with scratch/ holding: line-cut (B), line-cut + side-of-cell, narrow-cut (A), variant (c). All are relative to round 5 (d9d5c78ce). The extension did NOT hold, so I built no final state. The narrow cut is the strongest so far, but it breaks two rows.

Rows that move against main. Unlisted rows are as pinned, or a pinned refusal that now embeds as before (bar and vertex mirrored at Interval; 28 of 33 at 1e-12).

| row | round 5 alone | (c): vacuous few_ulps | B: line cut | B + side ext | A: narrow cut |
|---|---|---|---|---|---|
| cut rod, 16 rows (default/1e-6/1e-12) | all embed | all embed | ∪,rs turned+mirrored Departure 7v3/8v3 | same as B | all embed |
| cut rod @2e-13 | ∪,rs mirrored Departure | same | not run | not run | same as round 5 (main refuses ∪ mirrored too) |
| notched T−P mirrored f64 @1e-12 | Budget 4v1/9v5 | embeds | embeds | not run | embeds |
| notched T−P mirrored f64 @2e-13 | Budget | embeds | embeds | not run | embeds |
| seam B−A mirrored f64 @2e-13 (+0.7, 0.9) | Departure 3v1/5v5 edge 18v1 | Departure (same) | embeds | not run | embeds |
| notched T−P Interval, 4 unmirrored poses | refuse, as main | same | not run | not run | same |
| cone wedge −4.72 moved f64 (all ε) | embeds | embeds | not run | not run | NEW: Departure 1v1/4v1 edge 6v1 |
| vertex-on-face ∪,− mirrored f64 @1e-12, 2e-13 | embeds | embeds | not run | not run | NEW: Budget 3v5/9v1, 3v5/4v5; the test runs ~1600 s |

The four Interval bodies at 2e-13 fail in their builds under every variant, as main does. Seam B−A mirrored @2e-13 under (c): it does not embed. Under round 5 alone: it refuses at the same edge, not on the budget.

The extension (B + side-of-cell):
- The 8v3 cell has rulings on both u sides at gap 0. Dropping ruling 4, which has no end in the cell, leaves the corner (ellipse 1, ruling 2) at 10v5. That corner's ruling also lies on the cell's lo side, and present_corner then fails in graph_read, so the result is Local again.
- The other piece, 7v3, is a sliver v∈(−2.28e-15, 0) past the line v=0. It holds vertex 10v5 and is presented, not read as outside. A test that reads it as outside first (`vacuous` before the curved dispatch) does not take it either, because the vertex is in the cell.
- So the departure's failure is a corner whose ruling lies on the cell's side, in a sliver the round-5 window creates past the line. It is not "a ruling on a side" alone.

Seam strip (narrow cut, 2e-13): 3v1's extent u-end is One[2.78e-17, 7.0e-17], so round 5 holds. But the window's u-end is 3.0105e-15, not 7.0e-17. No cell is ever the strip alone. The strip lies in cells such as u∈(−0.049, 3.01e-15), which sheets reads On; they are presented, or once read Vacuous (by `vacuous`). The body embeds.

Slow set (hosted, default ε), round 5 against main, as sent before: cone top against box edge, wedge through collar, and collar bore wall (extent pinned (0, 1.1), read (−5.77e-15, 1.100000000000001)). The narrow cut has not been run through the slow set.

Your call: which variant to build on, if any. I have not restated pins and have no PR.
