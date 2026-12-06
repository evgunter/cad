M29 REPORT (reach-census lane). Full text: probe/M29-REPORT.md on boxfinish/reach-census @ e251920f46. Raw lines: probe/m29/*.gz. Everything below is measured unless marked.

INERT CHECK
- With M29=1 the corpus ran 457 passed, 3 failed. The same 3 fail on clean main (built separately):
  - m10_sym_drive_memo…every_leaf_reports_one_column…
  - sym_9…the_drive_writes_the_ladders_receipt
  - witness_premises_rows…a_point_replay_states…curved_documents
- The bit-exact golden drive rows pass with the probe on.
- Counting limits:
  - A node served from the drive's store is counted once, in the leaf that computed it.
  - A leaf that bisects on a failed node has no deciding read to attribute.

POPULATIONS
- Tour (demo-tour certified, which now runs past chaintol): 5 drives, 1,027 leaves.
- Corpus (the 54 driving modules' default tests, one test at a time): 331 drives, 35,477 leaves.
- M19's tilted cut on main (±0.05/0.1/0.2/0.4): 4 drives, 288 leaves.

KINDS, corrected against the code
The live lifts are the incidence certificates:
- carrier_net: a carrier as a net, so the composite bounds S(P(t))−C(t);
- within_band::measured_miss: an edge point's distance floor decided past the band;
- edge_nurbs::line_plane_ends;
- pcurve_cache's twin span hulls (|f| of a pcurve on its surface).
Each certifies an exact fact (this edge lies on this face) by a bound, so they sort with injective and the winding, not with bound/prune. Neither within_band nor edge_nurbs was in my census's list.
- The quad lane (L1) decides a sign on a volume enclosure (positive_volume_exact): a bound read against a sign, not a number handed back.
- The number-back routes (L6/L7 from_computed) were never reached by any leaf.
- Bound/prune lanes: the clearance engine (L3: 70 width crossings, 22 leaves) and the cell region (none at width). Section_bounds, ssi and spline_face were never crossed at all.

PART 2: what the lanes concluded where crossed at width
- No incidence lane left an undecided read in any leaf of any population. Where such a leaf did not certify, a Sym read decided it. Examples:
  - tour: assert_bound 257;
  - corpus: assert_bound 280, extrusion_normal_component 102, curve_pair_pose_clear 60, segment_gap 49, arc_span 32;
  - tilted: side_at_infinity_edge 83, bool_join_nearest 47.
  That is the read door's ground.
- Outside the off-mode rows, only three predicates are ever undecided at plain Interval inside a leaf:
  - cell_region_vertex_gap: 62 reads in 21 corpus leaves;
  - clearance_margin: 54 reads in 21 corpus leaves (L3);
  - positive_volume_exact: 4 reads in 4 tilted leaves (L1).
  The tour has none.
- PRICE OF A LIFT (the deciding read is inside a lifted lane, and every member answers):
  - tilted, L1: 4 leaves (the ±0.2 and ±0.4 roots and ±0.4's halves). positive_volume_exact reads one sign, clear of the band, at the centre and both ends of each. Subdivision cures it: 4 splits, no verdict.
  - corpus, L3: 11 leaves, all in two m10_6_clearance_assertion rows. Members cannot be tested: the clearance lane does not run at f64, so it is unknown whether they answer.
  - tour: 0.

PART 3: bisections that start at an undecided read at plain Interval
- tour: 0 of 813.
- tilted: 4 of 161, all L1.
- corpus: 1,160 of 33,059, made of:
  - 11 from L3;
  - 1,149 only from the three rows that drive with SymbolicDials::off(): r2_a_zero_term_budget…, the_tier_off_reproduces…, and a stackup row (path_fillet_joint_turn 1,023, carrier_endpoint_end 126).
- The corpus's other bisections:
  - 4,222 decided at Sym;
  - 27,632 on a failed node with no undecided read at all. 27,579 of those crossed no lift at width. The other 53 are Extrude/Loft failures in the contradiction corpus, the plain-memo row and e6_split_reads; their failure class was not recorded.

ADDENDUM 2: the deciding quantity at the members
- Clear of the band, one sign (subdivision cures it): curve_pair_pose_clear 60; side_at_infinity_edge 83; positive_volume_exact 4; 2 others.
- Both signs across the members (a real crossing in the leaf): assert_bound 99 (tour) and 261 (corpus); extrusion_normal_component 85; bool_join_nearest 47; segment_gap 39; carrier_line_circle 30; and smaller.
- Inside the band at every member (an exact fact read wide): arc_span 32, collinear_overlap 9, carrier_matches_mapped_source 7, carrier_endpoint_end 7, line_span 2. All are Sym reads, none in a lifted lane.
- The one lifted-lane decider with members (positive_volume_exact) is "clear". No lifted lane is "inside the band".

ADDENDUM 3: bracket reads of Sym values (lo, hi, certified_bracket, is_bounded, is_poison, told, and lifts) per leaf
- Tour: median 262, mean 2,356 reads; distinct nodes median 90, mean 456; 5.2 reads per node.
- Corpus: median 9, mean 1,577, max 187,588 reads; distinct nodes median 3, mean 149, max 13,801; 10.6 reads per node.
- Tilted: median 74,082 reads over 7,491 nodes; 9.5 reads per node.
- Pruning readers (bvh, topo::boxes, separation): 9,912 of 56.0 M reads in the corpus, under 0.02 %.
- By kind (corpus): is_poison 12.9 M, certified_bracket 11.0 M, lo and hi 7.6 M each, is_bounded 7.2 M, lifts 6.7 M, told 3.1 M.
- Readers (corpus): within_band 12.4 M, pcurve_cache 9.8 M, real.rs's generic defaults 8.8 M, carrier_net 8.1 M, linalg vec 6.7 M, edge_nurbs 6.0 M.
- So a per-node per-leaf memo answers 5 to 11 reads for each node it computes. The load is the incidence lanes and the linear algebra under them, not the box tree.

FOR THE DESIGNERS, in one line
On these populations the lifts cost 15 leaves' splits (4 L1 + 11 L3) and no verdict. The lifts that carry width every day are the incidence certificates, and they always concluded. Undecided leaves are decided at Sym reads.

NOT RUN / LEAST SURE
- Not run:
  - the slow set and the #[ignore] probes, which include ~10 off-mode drive rows;
  - nightly chaintol 2–4 links;
  - Python;
  - members beyond the per-drive budgets: 1,565 corpus leaves and 137 tour leaves skipped.
- Least sure:
  - the store's undercount of served nodes' crossings;
  - the 11 clearance leaves, whose members cannot answer at f64;
  - whether incidence width ever costs a certificate on a curved document over a wider box. None is in these populations; the tilted cut is planar.
