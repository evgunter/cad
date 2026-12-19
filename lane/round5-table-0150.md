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
