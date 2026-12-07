---
id: a-crossing-within-the-escalation-of-a-vertex-is-refused-on-the-pair-budget
kind: issue
title: A self-crossing whose every point lies within K·ε of a vertex is refused Budget after the walk spends its whole pair budget, where no station of it can be placed
status: open
opened: 2026-12-07
priority: P3
cost: M
refs: [footballs-crossing-beside-an-apex-run-out-of-cell-pairs-at-1e-6, the-verdict-door-probes-a-crossing-only-at-a-candidates-root-and-the-depth-floor]
---


## Finding

Found closing
`footballs-crossing-beside-an-apex-run-out-of-cell-pairs-at-1e-6`.
At ε 1e-6, `sweep`'s
`self_intersection_proves_injectivity::footballs_crossing_beside_an_apex_never_read_embedded`
builds footballs of `R = -0.9` and `-0.5` whose sheets meet on a
circle `5.69e-6` from the copy's lower apex vertex, inside the band's
escalation (`K·ε = 1e-5`). Traced on probe run 47780009619 (f64,
1,024 pairs): the root probe's `coincidence` lands on the circle at
`(4.93e-6, 0.4358797, 0)`, and `topo::cell_region::station_region`
answers `None` for it on face `1v3`, because
`topo::contain::curved_face_placement` escalates
(`Escalated { decision: Loop(Boundary), predicate: "bool_contact_vertex",
margin 5.689831207219156e-6, band (1e-6, 1e-5) }`). Every point of the
circle is that far from the vertex, so no station of the crossing can
be placed at this ε, and the verifier never has a witness.

The walk does not learn that. It halves `1v3 × 2v1` level by level
towards both apexes (17 levels, 1,021 splits at 1,024 pairs; 29 levels,
65,533 splits at 65,536) and refuses `Budget(Pairs)` naming the pair,
the whole budget spent on cells whose separation straddles zero at the
vertex. The verdict is right (never `Embedded`); its cause is not the
budget, and it costs the whole budget at whatever size the caller set.

## What is not known

Whether the walk should refuse such a pair at the vertex's band (an
`Uncertified`-shaped refusal naming the vertex, once a cell pair lies
within `K·ε` of a shared-nothing vertex contact) rather than split it,
and whether that is the same change as probing at more depths
(`the-verdict-door-probes-a-crossing-only-at-a-candidates-root-and-the-depth-floor`).
