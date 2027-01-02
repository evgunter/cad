---
id: a-sphere-walls-premises-are-pinned-for-parity-and-not-for-the-lifted-pass-being-off-the-log
kind: issue
title: a sphere wall's premises are pinned for parity and not for the lifted pass being off the log; torus walls and quadrature faces are not exercised
status: open
opened: 2026-11-28
priority: P3
cost: E
refs: [a-witness-records-curved-premise-checks-the-interval-replay-skips-so-no-curved-leaf-certifies, 7716]
---


Left by PR 7716 (the rounding lane's `Interval` re-read of a curved
closed-form face, `lifted_closed_form` in `crates/topo/src/props.rs`,
runs off the log on ledger row F48).

## What is seen

- **Cylinder and cone walls are pinned.** The rows in
  `crates/editor-core/tests/witness_premises_rows.rs` and
  `props::lifted_pass_rows` go red with the pass put back on the log
  (the plate, `cut_cylinder`, a cone beside a block).
- **A sphere wall is not.** A ball beside a block, unioned and apart:
  its `props_sphere_*` are on both verdict vectors and the vectors are
  equal, in `a_point_replay_states_the_witnesss_vector_on_curved_documents`.
  With the pass logged that row goes red on `plate_param` and
  `cut_cylinder` only. So for a sphere the row pins the parity of the
  two vectors and not the repair.
- **Why is not traced**: whether the lifted pass does not read that
  wall a second time in the body built (a wall the walk's sums already
  hold exactly, or a body no node takes, which puts check 7 on neither
  vector), or reads it and records nothing.
- **Torus walls and quadrature faces are not exercised** by any row of
  the repair.

## What would close it

A trace of which faces of the ball-and-block body the lifted pass
reads, and then either a sphere-walled body whose row goes red with
the pass logged, or a line in F48 saying why no sphere wall reaches
the pass. The same for a torus wall. A quadrature face takes another
path (the pass is the closed-form one) and wants one sentence saying
so, checked against the code.
