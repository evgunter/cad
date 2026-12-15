# Fork 12 — addendum 64: the built rule on the controls (2026-12-15)

The same for both of you. The implementer's two reports are below,
word for word. Two things in them bear on what you agreed, so this
one asks.

**What is measured** (its figures):

- The trigger now reads the clearance's own verdict, as you both
  asked (a side that meets the node's box, its points in the box or
  not). On the refusing cell the outcome and the bytes are unchanged;
  no node is unlaid without a side found.
- On the test set (1,198 tessellate calls) and the sphere map the
  rule never fires: no record in any case.
- On the 100 controls every run meshes with no round, the bytes are
  the same with the visiting order reversed, and a check reading finds
  no new trigger. **But the rule declines division points in 13 runs,
  none of which folded before it** (the division with the corrected
  merge clause had no round on any of them). After the declines the
  widest rim piece is 1.3935 steps (tube 0.1 of the ring, the declined
  point 0.39 of a step from the rim's end), with pieces of 1.21, 1.18,
  1.18, 1.14 and 1.11 on others. The widest piece on the cells that
  did fold was 1.076.
- In those case-2 records the node unlaid is in every row; the
  displacing point stands 0 to 1.53° off the line, which is 0 to 0.27
  of the tube's radius; the end is 0.054 to 0.39 of a step from the
  declined point. On the cells that folded (addendum 63) the offsets
  were 0.61° to 2.79°, which is 4.9 to 48 tube radii.
- **Case 3 occurs on the controls**: 8 records on the two-rim family
  and 2 on cell A (an edge that meets no carrying rim leaves a
  division line's node unlaid). The build counts these and keeps the
  line and the point; those runs mesh with no round. One of you made
  your yes to "a line for which none does is not laid" hold only
  while the count found no case 3 on ordinary bodies.
- Case 1 occurs too (an edge crossing the line): 28 records; the
  points are kept and the runs mesh with no round.

I have asked the implementer for: what bound sets the step on the
1.39-step cell and whether that piece is inside the rim's own sag
bound and the angular cap; each case-3 record's edge, row, offset and
what kind of edge it is; and the sweeps, the slanted cells and the
last cell, which are still running.

I dropped one thing you had asked for, the count of the same shape on
main: main lays no division lines, so it needs a different recorder
over every column. Say if you want it back.

**The questions.**

1. The rule as agreed declines points where nothing folded, and
   leaves rim pieces wider than a step by up to 0.39. Is that the rule
   you meant, with its cost, or is the trigger wider than the fault it
   was written for? If wider, say what the fault is that the sentence
   should name, and what you would need measured to place it.
2. Case 3 on the controls: does "a line for which none does is not
   laid" stand, given that the build keeps the line there and nothing
   folds?

---

## The implementer: the trigger on the clearance's verdict (01:36Z)

The case-2 trigger now reads the clearance's OWN verdict. Probe 6c… pushed (log below).
- While the probe records, `lay` stores every polygon side whose `Side::meets` holds the node's box. The displacing edge is that side's edge. Each record is flagged side_only when neither of the side's points lies in the box.
- An unlaid node with no side found is counted separately (no_culprit_unlaid).
- Pass 3 (the check) classifies pass 2's own unlaid nodes and declines nothing. Any trigger found there is reported as a finding.

Refusing cell (tube 0.001, 0.0127 step, State 3), measured with the new reading:
- The same 2 declines (θ 45° and 315°); meshes at 108; the same canonical bytes as before (fedca0278c873b3f).
- The verdict now also attributes 8v1's nodes (rows −45°, 0° and 45°, edges 13v1 and 18v1) as well as 5v1's (135°, 180° and 225°, edges 16v1 and 9v3). The point-only reading had seen only 5v1's.
- All the records are case 2; side_only = 0; no_culprit_unlaid = 0.
- Pass 3: 0 new triggers.

So on this cell the approximation was empty in outcome (the same declines), but it had missed attributions on one face. The ci set and pole map under the verdict reading, the controls and the sweeps (both with LANE_REV, the gap log and the check pass) have restarted on this binary. The earlier C2 ci and pole-map figures (zero records) came from the point-only build and will be re-read on this one.


---

## The implementer: the controls, the test set and the sphere map (01:40Z)

Case 2 (clearance-verdict trigger, probe 1a85137eed; the "6c…" in my last message was wrong), State 3 corrected, with the check pass and the gap log. Measured.

THE 100 CONTROLS:
- 100/100 mesh, no fold or correction round in either pass.
- LANE_REV: canonical bytes identical to forward order on all 100.
- Check pass: 0 new case-2 triggers on any control. No control needed more than one reading.
- Case 2 declined points in 13 runs (2 points each, mirrored):
  - one-rim r 0.1: c 0.55, 0.56 and 0.58 at δ 0.1; c 0.8 at δ 1e9, 1 and 0.3; c 0.85 at δ 0.2; c 0.95 at δ 0.1;
  - two-rim: 4 runs;
  - cell A: r 0.05 c 0.8798 at δ 0.1.
  - Canonical moved against State 3 corrected: one-rim 8, two-rim 4, cell A 1.
- None of these 13 folded before (State 3 corrected had no round on them). The declines remove points that were not causing a fold.
- Triangles on the 28 main-meshing runs: one-rim 2692 (S3 2808; main 2452), two-rim 1708 (S3 1816; main 1284), cell A 814 (S3 842; main 590).
- WIDEST RIM PIECE: 1.3935 steps, on r 0.1 c 0.95 at δ 0.1 (face 1v7, rims 5v3 and 7v5; the declined point was 0.3935 of a step from the end). Others: 1.2053 (c 0.85, δ 0.2), 1.1817 (c 0.58), 1.1807 (c 0.8), 1.1352, 1.1122.
  - So the 1.077 bound does NOT hold on the thick-tube controls. Tube 0.1, with the end up to 0.39 of a step from the declined point.
  - Widest lattice gap: also 1.3935 steps (the same cell).
- The count over the controls (pass 2, per record; one record per unlaid node × displacing edge):
  - one-rim: case 1 ×10 (every one at c 0.54 δ 0.1; edges 13v1 and 18v1, which cross the line 300°/60° with offsets 0.29°, 0.05 of the minor radius); case 2 ×28 (6 of them side_only); case 3 ×0.
  - two-rim: case 1 ×18 (end_dist 1.000 step, offsets 0–1.79°); case 2 ×10 (2 side_only); case 3 ×8.
  - cell A: case 2 ×2, case 3 ×2.
  - no_culprit_unlaid = 0 everywhere.
  - Case-2 rows: every row index occurs (row 0 beside the rim and row 1). Offsets run 0 to 1.53° (0 to 0.27 of the minor radius); end distances 0.054 to 0.39 of a step.
  - The case-1 cells hold their points and mesh with no round.

CI SET AND POLE MAP (same binary):
- ci: 418/6, the same reds. Zero records in every case on all 1,198 tessellate calls, so nothing declined; pass 3 also zero.
- Pole map: 48 cells, the outcomes identical to main and State 3; zero records.

Read (measured): on the ci set and the pole map case 2 never fires. On the controls it fires on ordinary thick-tube bodies that did not fold, and leaves pieces up to 1.39 steps. Its trigger (a node on a division line unlaid by a non-crossing edge meeting a carrying rim) is far wider than the fold it was built for.

The sweeps (gap and tube, with LANE_REV) are running; then the slanted cells and cell 5.
