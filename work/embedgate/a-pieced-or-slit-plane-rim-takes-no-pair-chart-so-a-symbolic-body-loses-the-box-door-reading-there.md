---
id: a-pieced-or-slit-plane-rim-takes-no-pair-chart-so-a-symbolic-body-loses-the-box-door-reading-there
kind: issue
title: A pieced or slit plane rim takes no pair chart, so a symbolic body's line edge there loses main's box-door reading at the pair
status: open
opened: 2026-12-20
priority: P2
cost: M
---


## Finding

Found by the review of PR 9689, EMBEDGATE's merge of main into the gate
(2026-12-20). Main added `Rim::pair_chart`
(`crates/topo/src/injective.rs:631`): a plane line edge's chart ends at
the pair, computed in the body's scalar and read through the read door
(`pair_chart`, `crates/topo/src/clearance.rs:7274`), so a parameter that
the point and the plane's origin both carry enters the coordinate once.

The gate's rims that `boundary_of` cuts at a tie take the default
instead, meaning "not read":
- a pieced rim's pieces (`crates/topo/src/clearance.rs:7105`);
- a slit's pieces (`:7231`).

Each site's comment says why: the piece is read on its class's lifted
carrier, and no stored-scalar row of it exists to compute in the body's
scalar. So a pieced or slit plane line edge on a symbolic body is read
off the lifted carrier's chart image, as before main's change. Where the
box-door reading would have decided the pair, it refuses instead.

That is a spurious refusal, not an unsoundness: the lifted image
encloses the same real, more widely. No row reads it:
`crates/topo/src/pair_chart_rows.rs` covers no pieced or slit rim.

## Fix

Compute a piece's chart ends in the body's scalar from its own edge's
carrier, at the piece's end parameters wherever the body's scalar holds
them (a meeting tie keeps its own, `rest_facts::MeetingTie::params`; how
a cut at a vertex reads its parameter there is to be read). Pin it with a
`pair_chart_rows` row on a pieced plane line edge on a symbolic body.
