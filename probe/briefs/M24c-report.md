probe-4 M24c (estimate was ~3 h; took ~2.5 h). Report: probe/M24-REPORT.md on boxfinish/probe-4 @ 8571572869. Serial runs (RAYON_NUM_THREADS=1, -j 1), box idle, all measured. "Same decision" = same predicate on the same Sym node id (a content hash of the expression) in the same leaf, the stricter of the two the tree offers; values were logged too.

1. WHAT A FINISH ADDS (slab, one leaf; the m10_8 pin's drive carries the same 788/1007)
- Switch on: 936 decisions, all build. Arm off: the same 936 build + 859 in the finish (= 788/1007 against 440/496).
- Of the 859: 732 SAME as a build decision (0.62 ms of deciding), 127 NEW questions (2.90 ms). None repeats an earlier finish decision.
- Time: finish 37.9 ms of a 54.7 ms Extrude (switch on: 13.3 ms). Deciding is ~3.5 ms of the finish; the other ~34 ms is outside sign_within (margin building, not split). So the repeats are 89% of the added decisions and ~2% of the added time.
- Repeats, by path (finish | build):
  * 300 = carrier_on_surface_1/2 108+108, carrier_endpoint_start/end 12+12, witness_* 36, interval_span_forward 12: check 2, tier3_local_checks_marked > recertify_stated > certifying_reattach > run_checks | certify_edge_spec > certifying_attach > certify_carrying at the edge's mint. The certificate is held on the edge (reachable); reattach is documented "every check run again" (policy_lane.rs:196): by design (read).
  * 420 = dihedral_arm 168, dihedral_wedge 168, dihedral_sign 84: tier3_local_checks_marked > edge_wedge_at (check 4, Choice), and wedge_decide inside reattach | edge_wedge_read / edge_wedge_description at the constructor. What the build keeps is the wedge CLASS (the edge's description); the sign and end are recorded as checks and handed back as the class alone (edge_wedge.rs:150-160). So the sign answer is not reachable from the body; the class is (read).
  * 24 ssi_hull_sup: read_or_derive on both sides. The held locus record is not read across a check/choice scope change (locus_certificate.rs:223), so it is derived again (read).
- New questions: pcurve_line/point_chart_incident 24+24 (2.8 ms, the finish's incidence reads); tied_vertex_ray 24; the rays' side_at_infinity_* 36; plane_eq_parallel 12; bool_ring_run_winding 6; session_box_reach 1.

2. DOCM9 SEARCH ROWS
- A RangeSearch holds its OWN DriveMemos (store per search; not the drive's, not none).
- Per probe: 2 nodes built (Profile, Extrude; both read the axis), 0 served within a search; every probe is a new box. Probes: 2 to 244.
- The Extrude's finish is 17-26 ms a probe with the arm off. The factor is all finish: arm off minus finish equals switch-on time (e.g. one_side_does_not_starve 1.84 s on; 8.17 s off, finish 6.15 s).
- No probe finishes a body an earlier probe of the SAME search finished. Exception across searches: one_side_does_not_starve_the_other runs two searches (depth 24, then 64), and the second rebuilds 210 keys the first held: 3.94 s (finish 3.06 s) of 8.0 s.
- Store on/off makes no difference to these rows (26.1 vs 26.4 s arm off).

3. name_frag_on_member_edge ON THE DIRECTED-SEARCH PLATE
- It is emit_union.rs's |p - q|, a union vertex against a member edge's end. In every leaf decision #47 escalates: Sym enclosure [0, w]; the tier is asked, climbs, proves nothing, undecided. Not deferred, not refuted; not frozen as far as the log shows.
- Early form: 1/4*sqrt(1 + 8x + 8x*sin(-atan2(1/16 + x/2 + x^2, 0)) + 16x^2 + 16x^2*sin(-atan2(..,0)) + sin(-atan2(..,0)))*sqrt(2), x the axis. It is identically 0 once atan2(y>0, 0) = pi/2 folds (y = (x + 1/4)^2 > 0 there), and the tier does not fold it.
- f64 reads exactly 0.0 at the nominal and at all six corner members taken (two refused leaves, the root). So it is an IDENTITY whose value is read twice: zero at every member, not a quantity ranging over [0, w].
- Its sibling #45 has the same [0, w] enclosure, has form 0, and is proved. The 420 ms is the finish that runs before it.
- read-door (b23c54871c, merged into my probe locally, not pushed): it does NOT build its editor-core test binary alone (m10_10_pins_interval's two SymRules initializers lack the new `read` field); I added that one field locally. On it, #47 is decided Zero by the read door, the level drive certifies its 1 leaf (0.89 s), and the row fails its OWN premise at docm9_range.rs:924: "the level drive certified 1 of 1 leaves under the cap, so the cap separates nothing" (2.06 s).

4. REVOLVED CIRCLE, mean of 3 (switch on | arm off)
| test | 0.104 s | 0.900 s |
| in session | 0.087 | 0.846 |
| profile | 1.0 ms | 0.9 ms |
| revolve | 85.9 ms | 844 ms |
|  of it finish | 0 | 759 ms |
|  of it build outside finish | 85.9 ms | 85 ms |
| assert + drop | 0.1 ms | 0.1 ms |
| outside session (set-up, teardown) | 17 ms | 54 ms |
| decisions / ms (ladder) | 333 / 73 (70) | 1,932 / 801 (795) |
- Arm off, finish: curve_pair_span_end_chord 16 decisions, 322 ms, all undecided after a climb; bool_torus_region_component 16, 241 ms (12 undecided); curve_face_end_run_at 16, 136 ms, undecided; pcurve_plane_chart_incident 8 ms, pinch_corner_after_leaving 8 ms. Build (both arms): pcurve_torus_chart_incident 10, 46 ms, climbs unproved.
- So ~700 of the 759 ms finish is three predicates climbing to no answer. Held: work/sym/an-indeterminate-torus-margin-builds-forms-of-a-thousand-terms-and-proves-nothing (open; names the first two). curve_face_end_run_at is named in no open row (one closed green row).
Nothing running. Read-door worktree /home/user/probe4-rd is local only.
