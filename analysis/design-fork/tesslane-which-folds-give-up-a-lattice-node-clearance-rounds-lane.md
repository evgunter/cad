Clearance box, the ×100 cell and the rounds count. Probe 3d21bc4c24 (switch LANE_CLEAR_DIV). Run-wide, removal off, SPINDLE and FLOORRUN on. I stopped the slivers as you asked. Your 23:21Z and 23:27Z messages did not reach me; this one did.

1(a) The trace: which u step the clearance box gets.
- With DIV2 columns, `general` is Some, so the nodes come from the one-division branch in `tessellate_trimmed` (trimmed.rs ~866–890).
- There `hu = gaps.min()`: the smallest gap between consecutive columns over the whole face, counting the window ends u0 and u1 as columns. Every node on the face gets this one value as `Node.step.0`.
- So the box's u step is not the gap beside the node and not the division step. It is the face's single tightest gap anywhere, set by the closest pair of end lines. In 1v11, r 0.05: 1.4602° (between −331.6198 and −330.1597), or 0.1597° at δ 0.1. r 0.02: 0.5971°.
- The v step is per node: the nearer of the rows on either side (45° here).
- `lay` (trimmed.rs:2270, box at :2441) is the only reader of step besides sorting. The box is BOUNDARY_CLEARANCE × step = 1/16 × step.
- The CDT plane's cell bound is a third value: `trimmed_metric` / `cell_metric` with nu = cols+1, i.e. the window over the column count (30° for 1v11), not the division step and not the gap.

1(b) The six runs with the box's u step taken from the run's division step (2π/n: 45°, 40° at δ 0.2, 30° at δ 0.1, 32.73° for r 0.02 at δ 0.1): NO fold round in any of the six. Triangles:
- r 0.05 c 0.8798: 214 at δ 1e9, 1, 0.3 (was 222); 230 at δ 0.2 (238); 274 at δ 0.1 (290).
- r 0.02 c 0.8798: 210 at δ 1e9, 1, 0.3, 0.2 (218); 258 at δ 0.1 (270).
Nodes no longer laid:
- r 0.05, 1v11, every δ: the end-line nodes at −331.6198 and −28.3802 (the column through the fold's N0 and N10). The imported −330.1597 and −29.8403 stay. At δ 0.1, 2v5 also loses −330 and −30, which sit 0.16° from the imported lines.
- r 0.02, 1v11: all four end-line nodes, −331.6198, −331.0227, −28.9773 and −28.3802. Only division nodes remain.

1(c) With the switch on:
- Item 4's 100 runs: one-rim 50/50, two-rim 20/20, cell A 30/30. Zero runs take any fold or correction round.
- ci set: the same 6 reds as the last run-wide log, 1515 face rows, no outcome or rounds change. Triangles 300006 → 299958 (−0.02%), all on one face: survives_near_full_wedge_pole_junction_unwrap 3v1, −48.
- The designer's "no round and nothing worse" holds on these sets, with one exception: item 2 below.

2. The ×100 cell with its end exactly on the division point (r 0.1, c 0.7071067811865476, LANE_SCALE 100, δ 0.1): with run-wide alone there is no correction round (5v1 and 8v1 corr 0, 6688 triangles, at ε 1e-9, 1e-6 and 1e-12). With LANE_CLEAR_DIV on, 8v1 takes ONE correction round and meshes (6688 triangles, other bytes). So the wider box costs a correction round here. I have not yet dumped what it corrects.

3. The 114 faces holding the 155 curved angle-holding edges, on today's main (removal off) over the ci set:
- 106 take no round;
- 8 take rounds, all in rows built to take them:
  - a_cell_a_node_left_is_held_to_delta_by_the_correction 5v1: 2 folds;
  - a_first_guess_four_times_coarse 1v5 and 4v1: 2 folds plus 4 and 5 corrections;
  - a_pole_triangle_through_the_axis 1v5 and 4v1: 1 fold plus 3 and 4 corrections;
  - an_over_delta_first_guess 1v5 and 4v1: 1 fold plus 3 and 4 corrections;
  - route_rows k_stream 4v1: 2 folds.

The pole map (cheap, 11 s): 160 curved and 0 straight angle-holding edges, on 80 face runs.
- 38 take no round;
- 33 take fold rounds and mesh: 1e-3 from the pole at every δ, 1–12 rounds; 1e-7 at δ 0.2, 0.1, 0.07, 1e-3 and 2e-4;
- 9 refuse FoldedTriangle after 28–32 rounds: 1e-7 from the pole at δ 0.05, 0.02 and 0.005, in all three orders (5v1 or 3v3);
- no correction round anywhere on the map.

Next, unless you redirect: what the ×100 cell's correction round corrects under LANE_CLEAR_DIV, then the slivers.
