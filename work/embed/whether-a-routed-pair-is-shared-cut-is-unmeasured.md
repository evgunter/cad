---
id: whether-a-routed-pair-is-shared-cut-is-unmeasured
kind: issue
title: Whether a routed pair should be cut off its shared line's side is unmeasured: the split leaves routed pairs off shared_cut
status: open
opened: 2026-12-15
priority: P2
cost: M
---

## Finding

Filed by EMBED's implementer while merging main (`c2eeeca939`) into
`embed/wedge-clears` (PR 8359), on the EMBED orchestrator's ruling.

PR 9317 (`embedchart/collinear-chain`) gave `split_by` a `near`
argument. When a touching pair has shared features, `shared_cut`
(`crates/topo/src/clearance.rs:6448`) places the cut off a shared
line's side. On this branch, `near` also carries a fourth field,
`routed`. For a routed pair (faces that share an edge, which distance
alone only clears), `near` holds the faces' shared edges, which are
read to route the pair.

The merge passes `near` to `split_by` only for pairs that are not
routed (`crates/topo/src/clearance.rs:2807-2821`). A routed pair is cut
as any other pair is.

**Why that was chosen.** `shared_cut` was measured on main, where no
routed pair exists. The routed walks reviewed on PR 8359 were measured
without it, so keeping routed pairs off it leaves them unmoved.

**Open.** Whether a routed pair should also be shared-cut is a
separate measurement. Run the routed rows with the filter removed, at
ε 1e-9 and 1e-12, and compare cell counts, verdicts and times. The
routed rows are the crossing rows, the control tongue, the notch, and
the flat and turned cone. Keep the filter or drop it on that reading.
