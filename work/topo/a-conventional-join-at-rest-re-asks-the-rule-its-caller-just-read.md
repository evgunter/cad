---
id: a-conventional-join-at-rest-re-asks-the-rule-its-caller-just-read
kind: issue
title: describe_at_rest re-asks the must-carry rule over a pair whose caller read the edge's wedge one call earlier
status: open
opened: 2026-11-30
priority: P4
cost: M
---



Found by STRUT while it gave the sweep's wedge-rest rule one home
(`sweep::swept::rest_by_wedge`, PR 7866).

The sweep verbs read an edge's whole wedge with
`topo::edge_wedge_description` (`crates/topo/src/edge_wedge.rs`). On
`MustCarryDescription::Conventional` they call `describe_at_rest`.
Callers: `swept::store_demanded` for extrude's struts and cap rims and
the loft's hinges, and `revolve::upgrade::upgrade_intersection` after
`Body::dihedral_across`. For a scaffold edge between two surfaces,
`Body::describe_at_rest` (`crates/topo/src/attach.rs`) then runs
`Body::reask_on` → `geom_brep::reask_pair` over the same pair, carrier,
interval and reach. That is the must-carry rule a second time, one call
after the first verdict, and it can refuse (`RestJoinUndecided`,
`RestJoinMixed`) where the first read said under-determined.

The sweep cannot drop the second ask itself. The `Conventional` arm
carries no description, and building the pair description in the sweep
would be a second spelling of `describe_at_rest`'s rest logic. The fix
is on topo's side. Either `edge_wedge_description`'s conventional arm
carries the description it rests as, or a door rests an edge on a
verdict its caller has already read. Either way the two reads cannot
disagree, and the second goes away. No behaviour change is expected
unless the two reads can disagree today, which would itself be the
finding.
