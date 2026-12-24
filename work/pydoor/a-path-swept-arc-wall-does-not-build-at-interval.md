---
id: a-path-swept-arc-wall-does-not-build-at-interval
kind: issue
title: path_sweep of the D section along an L has not been re-run at Interval since its joints became shared rows
status: open
opened: 2026-12-06
priority: P3
cost: E
---


## Finding

The test sweeps a section with an arc wall along an L (`line 2`, a
quarter turn about `x = 3`, `line 2`). At `f64` the chain builds, tier 3
clean, with Pappus's volume. At `Interval` it refuses. Two sections
were tried, both from
`crates/sweep/tests/a_profile_swept_along_a_chain_is_one_body.rs`:
- the D (`d_section`), whose top edge runs tangent into its arc;
- a square whose `−x` side is bowed into an arc meeting its neighbours
  at corners.

Both refuse on the same edge. CI, PR 8475, job "test (kernel)", default
ε:

> an Euler operation refused: edge EdgeKey(16v1)'s description does
> not certify: the crossing angle (not a sampled check) escalated:
> enclosure [0e0, 2.687333159032528e-12] cannot be classified against
> the ambiguity band (1e-12, 1e-11)

This is the bowed square, run 47635609890. The D gave the same message
with enclosure `[0, 1.23e-12]`, run 47631738487.

The square of the same L, with no arc, builds at `Interval` and
`Sym<Interval>` (`an_l_builds_at_interval`). So it is the arc's wall:
- an edge between the arc's wall and a neighbour is stated as a
  transverse crossing;
- the faces meet at an angle whose box contains zero, so the edge is
  tangent or near it.

The likeliest edge is a joint ring edge of the arc's run (cylinder to
torus, G1), described at mint as a crossing before
`swept::rest_shared_row` restates it. The tangent-strut reading this row
first gave is ruled out by the bowed square.

Not yet known:
- which edge 16 is;
- whether `revolve` (partial) of the bowed square at `Interval` refuses
  the same way.

**Narrowed after a merge of main** (run 47639236639, same PR). The bowed
square now builds at `Interval` at the default ε and at 1e-6, and every
joint states a touching shared row. It still refuses to build at ε = 1e-12. The pin reads only that the
build refused, not what the refusal says, so the first step here is to
read that refusal. The
D was not re-run after the merge. The suite's row
`an_l_of_a_bowed_square_states_its_joints_at_interval` is pinned red at
ε = 1e-12 alone and cites this row.

**The bowed square builds at every ε** (PR 9514): a joint ring edge
between two analytic walls is a shared row read over the whole row by
C7's contact reader (`row_contact`), which reads it touching at
ε = 1e-12 too, so the suite's row runs unpinned. The D was not re-run.

Signed (PYDOOR chain-sweep lane, PR 8475).

- 2026-12-24, tracker clean-up: P3, from P2: the bowed square builds at every ε (PR 9514); what is left is one section nobody re-ran.

## Where it stands (2026-12-24, tracker clean-up)

Add an `Interval` row for `d_section` to `crates/sweep/tests/a_profile_swept_along_a_chain_is_one_body.rs`, at each ε. If it builds, close this.
