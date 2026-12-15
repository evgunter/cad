# Round 15 evidence: three reads of the conic's point

Measured against main at 7e37b47ce and against the unit code at 871cde5af
(`oneround/conic-distance-walk-wip`) with the patch in
`stored-point-and-own-read.diff` applied in a scratch worktree. The patch
switches the walk between two reads with `CDW_READ`:

- `anchor` (default): the point read about the surface's anchor,
  `(C(0) − o − a·û) + a·û cos θ + b·v̂ sin θ`, pose lever
  `L = |c − o| + max semi-axis (+ R)`;
- `own`: the conic's own `point_at` and its derivatives, pose lever
  `|stored point| + terms + |o| (+ R)`, `terms` the larger semi-axis for a
  centre-held conic and `|C(θ) − stored point|` for an ellipse held on its arc.

`Conic::stored_point` in the diff is measurement-only: nothing in the tree
gives a conic's stored point today.

Files:
- `v2_{anchor,own}.tsv`, `v3_{anchor,own}.tsv`, `edge_{anchor,own}.tsv`: the
  batteries (main's are `../r8/v2_base.tsv`, `../r8/v3_base.tsv` and
  `../r8/edge_main_pos.tsv`);
- `tab.py`: the v2/v3 table, judged against the polar-factor oracle with
  `../r8/an.py`'s rule;
- `tests_{anchor,own}.txt`: the near-gap families and the three store rows
  under each read;
- `edge_{main,LDF}_why.tsv`, `cdw_edge_why.rs`: the 24 edge rows traced
  (whole arc, the root on a centred span, `run_on` from the root to the
  arc's start).
