---
id: main-red-geom-breps-recourse-roster-misses-nine-consts-and-two-forwarders
kind: issue
title: Main red: geom-brep's recourse roster finds nine undeclared const carriers and two undeclared forwarders (curve_face, props, tangent, curve_pair)
status: closed
opened: 2026-12-01
closed: 2026-12-05
priority: P0
cost: E
---


Filed by the turn-lever lane (PR 7262), at the ONEROUND orchestrator's request
(implementer discipline §6). The unit touches none of these files.

`geom-brep`'s `recourse_roster::every_decided_name_is_read`
(`crates/geom-brep/tests/recourse_roster.rs:271`, slow set) is red on main
`f8553c3ebf`. Measured 2026-12-01 under `--profile ci --ignore-default-filter`,
at ε 1e-9. It was red on main `d6ba04d871` too (2026-11-30), on consts in
`curve_face` and `props`; that list was not compared line by line. The
assertion lists:

```
a site names the const `AT_CREASE`, not declared a carrier: curve_face/composite/walk.rs: AT_CREASE
a site names the const `ROOT_ON`, not declared a carrier: curve_face/composite/walk.rs: ROOT_ON
a site names the const `STRETCH`, not declared a carrier: curve_face/composite/walk.rs: STRETCH
a site names the const `NARROW`, not declared a carrier: curve_face/line_patch.rs: NARROW
a site names the const `WINDING`, not declared a carrier: curve_face/line_patch.rs: WINDING
a site names the const `LOBES`, not declared a carrier: props/curved.rs: LOBES
a site names the const `LOBE_VERTEX`, not declared a carrier: props/curved.rs: LOBE_VERTEX
a site names the const `SIDE`, not declared a carrier: props/curved.rs: SIDE
a site names the const `TANGENT_DRIFT_COAXIAL`, not declared a carrier: tangent.rs: TANGENT_DRIFT_COAXIAL
a forwarder no carrier declares: `past_band` hands its parameter `name` to a decide site, so its callers' names are read nowhere — declare it a `NameCarrier::Call`: curve_face/line_patch.rs: past_band: name
a forwarder no carrier declares: `ends_as` hands its parameter `row` to a decide site, so its callers' names are read nowhere — declare it a `NameCarrier::Call`: curve_pair/pose.rs: ends_as: row
```

The files last changed on main as follows:
- `curve_face/composite/walk.rs` and `curve_face/line_patch.rs`: `2d64bf2a8f`;
- `props/curved.rs`: `c609fb1cbc`;
- `tangent.rs`: `f46c794d89`;
- `curve_pair/pose.rs`: `6e2abeaacc`.

The row a PR meets is the merge ref's, and only when its diff edits the
roster (`a-src-change-that-moves-a-decide-site-skips-its-crates-recourse-roster`).
No other row under `work/` names these sites. The closed
`main-red-geom-breps-recourse-roster-misses-three-ssi-enclose-cone-sites`
is a different list.

**Owed:** each owning program declares its consts as `NameCarrier::Const`
and its two forwarders as `NameCarrier::Call`, or routes them through a
declared carrier.

## Closed

Already green on main `187e778503`: probe run 47579849135 (`slow=true`) passes `geom-brep::all recourse_roster::every_decided_name_is_read`. The roster lines for all nine consts and both forwarders (`past_band`, `ends_as`) landed with GREEN's PR #8086 (`green/p1-batch-a`, commit `434bb75458`), which did not close this row. Closed by `green/census-batch`.
