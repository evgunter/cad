---
id: tier-3-computes-face-runs-no-production-code-reads
kind: issue
title: Tier 3 computes and keeps every face's edge runs and fan vertex runs, which no production code reads
status: closed
opened: 2026-12-15
priority: P4
cost: E
closed: 2026-12-24
branch: embed/tier3-store-goes
---


Found by the second review of contact-depth (PR 8634), at `1a793f283f`.

## Finding

Since PR 8634 the embedding question reads no run of a face, yet tier 3
still computes and keeps every face's run from each of its edges and
from each fan vertex:

- `Tier3Facts`' `edge_runs` and `vertex_runs` (`crates/topo/src/rest_facts.rs:170-171`),
  filled by `keep_edge_run`, `keep_vertex_run` and `keep_fan_runs`
  (`:231`, `:238`, `:253`), in the hand-built fixtures' facts (`:590`,
  `:593`) and in the at-rest finish (`crates/topo/src/validate.rs:8649`,
  `:8720`), each through `WedgeReach::runs_from_edge` /
  `run_from_vertex`;
- read only by `Tier3Facts::edge_run` / `vertex_run` (public,
  `rest_facts.rs:506`, `:513`) and the two test meters
  `edge_runs_beside_their_reference` and `edge_runs_beside_their_stations`
  (`:605`, `:638`) and their rows.

Every at-rest finish pays for the stations and the run of each face
from each edge, for nothing a verdict reads. `keep_fan_runs`' doc is
corrected on PR 8634; the computation is not removed there because
`edge_run`/`vertex_run` are public and the meters have rows of their
own.

## Open

Remove the computation, the two fields, the public readers and the
meters with their rows (or name a reader that needs them), and say
what the finish's cost does.
