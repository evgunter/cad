Case 2 (State 3 corrected + LANE_C2) on the ci set and pole map, and the order checks. Measured. Probe a21e3cfb5e, with a check-pass switch added since.

ci set (mesh, profile ci): 418 pass, 6 fail out of 424, the same 6 reds.
- The count over the ci set: ZERO nodes unlaid on a division line that a rim of the face carries. That is case 1: 0, case 2: 0, case 3: 0, and the interior-row variant: 0. DIV2C2BODY reads declined = 0 on all 1,198 tessellate calls.
- So nothing is declined, and pass 2 runs on the same input as pass 1, which is State 3 corrected.
- I did not compare the meshes bit for bit on ci. The fold log holds both passes' rows (2,976 against 1,515), so a per-row comparison needs pass tags, and I have not added them. That pass 2 equals State 3 corrected is inferred from the zero declines and determinism; unchecked.
- Pole map: the 48 cells are identical in outcome to State 3 corrected and to main (39 mesh; the 9 pinned refusals). Case counts: 0 / 0 / 0, declined 0 everywhere.
- The same shape on MAIN (a node dropped for a boundary point offset along the turn, on ordinary bodies): NOT counted. My recorder classifies only division lines, and main lays none. Unchecked; it needs a separate count over all columns.

Passes and order (the designer's requirement):
- The rule reads pass 1's record once. Pass 2 declines the union of the triggers; no pass removes a point because of another pass's removals.
- Check pass (LANE_C2_CHECK): pass 2's own unlaid nodes are recorded and classified in a third run whose mesh is discarded.
- On the refusing cell (tube 0.001, 0.0127 step): pass 2 declines θ 45° and 315°; pass 3 finds 0 new triggers.
- With the visiting order reversed (LANE_REV), on the same cell at δ 1e9 and 1: identical canonical AND index bytes (fedca0278c873b3f), the same declines and 0 new triggers.
- So every cell run so far needed exactly two passes, and the check pass added nothing.
- The controls with LANE_REV and the check are queued after the current controls run.

Still running: the 100 controls under case 2, then the dense gap sweep (tubes 0.001 and 0.01) and the tube sweep (0.01, 0.003, 0.001, 0.0003).
