---
id: the-tangent-tables-finer-schedules-read-the-first-ones-drift
kind: issue
title: The tangent table halves its schedule to halve the curvature drift, and reads the first schedule's drift every time
status: closed
opened: 2026-12-26
closed: 2027-01-02
pr: 11545
priority: P2
cost: E
---


Found on main at 9a2f838eec7 (2026-12-26), looking for a table that settles on a finer schedule.

**What the code says it does.** `tangent_table` (`crates/topo/src/boolean/contact_verify.rs`): a pass
whose only unsettled reading is the curvature drift between samples "is read again on a schedule
twice as fine, its drift half as large, up to `REFINE_HALVINGS` times".

**What it does.** In `tangent_table_at` the loop builds the new schedule's `bounds`, and then

    let argued = *argued.get_or_insert_with(|| bounds.argued_drift(band));

`argued_drift` hands back the drift as well as whether it has an argument, so the first schedule's
drift is kept for all seven passes. No finer pass can settle what the first did not.

**Measured.** Two walls of radius 16.08 ε and 19.86 ε that cross their locus at a lean of 0.1 (the
`drifting` pair of `the_lever_is_picked_at_the_sample_and_the_drift_read_past_it`). By the length of
the arm the second order is levered at, bisected to its last digits:

- too short, the table refuses in band on `SecondOrder`, with 6,141 verdicts, all seven passes;
- past about 13.9 ε it touches, with 57, the first pass alone.

The shortest arm found to touch does so on its first pass.

**What it costs.** Contacts refused that a finer schedule would certify, and six passes for nothing.
No wrong answer: the drift read is too large, never too small.

**Closes when** each pass reads its own schedule's drift, whether it is argued still asked once, with a
row for a pair that touches on a finer schedule only.

## Closed (2027-01-02, TANG)

Whether a drift is argued is no longer asked: one bound serves every pose, so
each pass reads its own schedule's drift.
`the_lever_is_picked_at_the_sample_and_the_drift_read_past_it`
(`crates/topo/src/contact_verify.rs`) holds both sides: the same walls 13.6 ε
long touch on a finer schedule while the first one's drift leaves them in band,
and 13.4 ε long they are in band by the finest schedule's own drift.
