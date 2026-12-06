probe-4 M24b (full table: probe/M24-REPORT.md on boxfinish/probe-4 @ cc1b448416). Main c3b07ca163, store on as shipped. nextest -j 1, slow set included, one run each, box idle. Bar: fast = the 1.0 s budget; slow = in nextest.toml's default-filter (nightly). M10 figures are read. Format: switch on | box arm off (M10 off).

- slab m10_3 a_macroscopic_box..: pass 0.031 s, 1 leaf, 440/496/0 | PASS 0.073 s, 1 leaf, 788/1007/0 (M10 33.8 ms). Fast set, inside.
- a0 plate m10_8_the_a0_set_is_a0_alone: pass 0.431 s | PASS 0.744 s, 2 drives x 1 leaf, 1847/2276/8 each (M10 1.72 s). Slow set; under 1.0 s anyway.
- two-parameter plate: pass 1.90 s, 31 replays, 9 cert / 7 ref | FAIL 6.10 s, 31 replays, 0 cert / 16 ref (M10 FAIL 27.1 s). Band-parameter plate: pass 3.62 s | FAIL 6.22 s, same (M10 27.3 s). Both slow set.
  Printed: "the box should certify SOMETHING: Receipt { certified: 0, refused: 16, splits: 15 }" / "a band must not stop certification: ..". The 16 are the depth budget on the plate's Extrude (node 21). Its finish refuses Extrude(NotFinished { VolumeUncomputable { solid 1v1, Face { face 7v1, Escalated { Indeterminate { MarginDiag(Invalid), "props_chart_junction_closed" }, check: Inventory } } } }) in 21 of 31 failing finishes, and with props_meridian_on_surface (check Exact, M10's refusal) in 10.
  HELD: the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number (parked on [ev] PR 7852). The 27 s to 6 s drop is not the store (6.00 vs 5.98 s leaf time on/off); its cause was not measured.
- the_certification_width_is_no_longer_bounded_by_epsilon: pass 3.36 s | FAIL 6.03 s; settles at 0.468896 (M10 0.21516, FAIL 9.27 s), 1 - lo = 0.531. Slow set.
  The refusal past it: OrientationUndecided { Volume { Indeterminate "positive_volume_exact" }, aimed 6, set_aside [..] } (31 finishes), beside the zero-depth side's ExtrusionEscalated "extrusion_normal_component" (that side fails on the switch too).
  HELD: check-7s-volume-reading-is-loose-over-a-box (open). M10's ray part is gone.
- m10_8 plain pin (m10_8_the_shipped_set_is_inert_on_straight_geometry): pass 0.073 s | FAIL 0.176 s, 788/1007/0 against the pinned 440/496/0 (1.79x / 2.03x; M10 5.4x / 6.3x). No refusal: the finish's own decisions (the slab shows the same 788/1007). HELD: this row.
- m10_3 driving_writes_nothing: 0.062 | 0.165 s, fast set, inside.
- sweep revolved circle: 0.117 | 0.956 s (0.923 s store off) (M10 2.30 / 1.01 s). Fast set, inside by 4%. Not decomposed today.
- docm9 fast rows: a_parameter_field_boxes_directly 0.052 | 0.088; the_query_does_not_touch.. 0.035 | 0.092; a_side_with_nothing_to_find.. 0.035 | 0.124. All inside.
- docm9 search rows, slow set, 4.3x to 5.3x arm off: one_side_does_not_starve 1.71 | 9.00 (M10 7.26); the_search_finishes_soon 1.34 | 6.02 (4.72); every_value_inside_the_proof 1.19 | 5.34 (4.36); the_first_boundary_stops.. 1.02 | 4.87 (3.51); a_gap_between_two_lines 0.53 | 2.55 (1.98); a_boundary_past_undecided 0.22 | 0.95 (1.87). Not decomposed: they run a RangeSearch, which my node lines (drive leaves only) don't see.
- docm9 the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot: PASS on both arms now (M10: main's own red), but 71.0 s on | 68.9 s off (slow set). Its level drive: 51 replays, 0 cert / 26 ref. The Union refuses in every replay with Naming(Escalated { Indeterminate { Enclosure [0, w] }, "name_frag_on_member_edge" }) after a ~420 ms finish.
  NEW as a cost: no work/ row names that predicate.

Summary against the row's closing test (arm off): every fast-set row is inside 1.0 s except the m10_8 pin, which fails on decisions, not time; the revolved circle is close (0.956 s). Red arm off: the two plates (parked row), the width row (check-7 row) and the m10_8 pin (this row). The directed search's 70 s is the same on both arms, so it is not the arm's.
Not taken: a_boxed_rectangle (M10's out-of-memory row); per-node split of the docm9 search rows and the revolved circle; repeat runs.
Probe branch pushed; nothing running. Done unless you want more.
