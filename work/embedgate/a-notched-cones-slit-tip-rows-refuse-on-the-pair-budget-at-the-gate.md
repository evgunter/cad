---
id: a-notched-cones-slit-tip-rows-refuse-on-the-pair-budget-at-the-gate
kind: issue
title: The notched cone's three slit-tip rows refuse on the pair budget at the at-rest gate, before any split
status: open
opened: 2026-12-17
priority: P2
cost: E
---

## Finding

CI's `test (kernel)` job on PR 9553 (run 50141295039, job 154615775132, head `dd8728c2c3`, default ε, `--profile ci`) reds all three rows of
`crates/topo/tests/a_slit_tip_at_a_cone_apex_reads_its_full_turn.rs`, each at the
fixture's own finish (`:270`, "the notched cone is not a finished body"):
- `the_cone_carries_the_ruling_as_a_slit_to_its_apex`;
- `a_split_through_the_apex_at_the_slits_tip_builds`;
- `a_split_through_the_apex_reversed_or_near_the_slit_builds`.

Each refuses "whether the boundary meets itself is undecided: the question
examined 65536 cell pairs, its budget", `Budget { Pairs }`, in about 31 s each locally.
They were also red, the same way, in a local topo run on PR 9542's branch
merged with the gate (2026-12-17).

The rows that held these tests describe a different refusal. A closed
heldrecords row holds the fixture's unrecorded slit
(`work/heldrecords/the-notched-cone-fixture-holds-its-ruling-slit-unrecorded.md`).
The parked P0 row
`work/embedgate/a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate.md`
names this module among the slits read as a crossing (`BoundaryMeetsItself`).
None names the pair budget.

The refusal kinds involved (`EmbeddingUncertified`, `SelfContactUnread`, `BoundaryMeetsItself`) exist only on the gate: none appears in `crates/` on main `2bc8597ba0`, the gate's last main merge. So the gate's at-rest gate brought it. Which gate merge first turned it red has not been traced.

## Fix

Trace the pair the budget is spent on, then either certify it or move the
three pins to the refusal with the row that owns the budget.
