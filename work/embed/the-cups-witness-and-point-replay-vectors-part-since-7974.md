---
id: the-cups-witness-and-point-replay-vectors-part-since-7974
kind: issue
title: The cup's f64 witness and its Interval point replay state different verdict vectors since PR 7974; the parity row is pinned red on it
status: open
opened: 2026-12-05
priority: P2
cost: M
---


Filed by GREEN's `green/editor-pins` lane. A fix row for `work/green/main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686.md`, which GREEN closed by pinning; the bisect is BOXFINISH's, on that row's `## Bisected`.

**What turned.** `editor-core`'s `witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents` (slow set) turns at PR 7974 (`embed/stuck-typing`, merge `128db74224`, green at `0d7d0166be`): "vectors part on [\"cup\"]". The `f64` witness's `certifying_vector` and an `Interval` replay's at the authored point differ on `cup` (the revolved-wall document) and on no other curved document or the ball. Measured on main `56795a1a91`, the same at ε default, 1e-6 and 1e-12 (probe runs 47600833124, 47600840915, 47600846478). Which of the diff's changes (`topo`'s `injective`, `clearance`, `rest_facts`, `validate`; `editor-core`'s `clearance`) moves the cup's vector, and on which lane, is not traced.

**What GREEN did.** The row is pinned red with `test_utils::pinned_red::row` at every ε row on the text `vectors part on ["cup"]`, so it reds the day the cup's vectors agree again or when any other document parts too.

**Owed.** Trace which change parts the cup's two vectors and on which side the new verdict sits; make the witness and its point replay record alike (the row's premise), then drop the pin. The row is BOXFINISH's (PR 7344); its lane-parity work (`work/boxfinish/the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same.md`) reads the same pair of records.

Reproduce: `cargo nextest run -p editor-core -E 'test(=witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents)'` at `0d7d0166be` and `128db74224` (at this row's pinned head, call the `_row` function directly to see the raw stop).

Signed: (GREEN orchestrator)

## Traced (BOXFINISH lane-partings, 2026-12-13)

Run on main `6de718b296`. The cup's witness parts from its replay on
the zero-width box at the nominal in its `Shell` row: `f64` logs
`offset_chart_motion` where the box lane logs `session_box_reach`.

A backtrace places the box lane's extra entries (823 of them) in
`topo::shell::cavity_embedded`. The shell asks it only where
`CavityGate::at` answers `Asks`, which is at `Interval` and
`Sym<Interval>` and not at `f64`. With the gate answering
`WaitsOnTheEngineRows` at both lanes, the cup's records are equal, and
so are `vessel`'s, whose parting has the same cause.

So the pair this row holds is the cavity gate's one-lane pass. The fix
is `work/embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`'s
switch, and the parity test pins `cup` to that row. Whether this
row's own premise check
(`witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`)
parts at the same site was not run.
