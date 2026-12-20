---
id: main-red-a-rational-walls-plane-three-eps-off-its-edge-refuses-limb-2-at-the-default-eps
kind: issue
title: main red at the default eps and 1e-6: m5_pr7_ssi's rational-wall row refuses limb 2 where it asks a branch, and blocks the gate of any PR that edits its file
status: closed
opened: 2026-12-06
priority: P1
cost: M
closed: 2026-12-17
pr: 9519
branch: green/sweep-pins-1217
---


Filed by SECTARMS's `sectarms/limb3-halves-cover` lane (PR 7776), whose
hosted gate is red on this row.

## Measured

`geom-brep::all m5_pr7_ssi::a_rational_walls_plane_three_eps_off_its_edge_certifies_as_mid_wall`
(`crates/geom-brep/tests/m5_pr7_ssi.rs`), on main `465ab12b93`
(2026-12-06), dev profile at `opt-level = 1` as the hosted gate builds
it, 16 s:

```
weights 2, ½, 1, 4, the plane 3ε off its edge at ε 1e-9: expected a branch, got ssi: limb 2 (control-hull sup-norm bound through its pcurve) bounds the fitted carrier's distance from the locus it claims by 1.634298373860002e-8 m, past the tolerance
```

and at `CAD_TOLERANCE_EPS=1e-6` the same wall, `1.6464791704751027e-5 m`.
The message is identical on PR 7776's merge with that main, at both
bands. At 1e-12 the merge (with main `900434cb09`) refuses the same wall
at `1.6467214166407223e-11 m`; main itself was not run at 1e-12.

The finding itself has a row,
`work/ssiedge/a-rational-walls-plane-three-eps-off-its-edge-is-red-on-main.md`
(open since 2026-11-25, red then on `aa5bee4e4` with the same bound):
limb 2's bound on the fitted carrier reads loose under the weights
`2, ½, 1, 4`. This row is the main red it leaves.

## Why it is a gate matter

The row is in `.config/nextest.toml`'s slow set, so a PR's gate runs it
only where the diff edits `tests/m5_pr7_ssi.rs`, and then `gate ok`
cannot go green whatever the PR does. PR 7776 edits one pattern in that
file (a certificate's tube read by `radius`).

## What would answer it

The ssiedge row's fix; or, until it lands, the row pinned red to this
stop (`test_utils::pinned_red`) so that a PR editing its file is gated
on what it changed.

## Closed (2026-12-17, PR 9519)

Green on main, so not pinned. The ssiedge row this was the main red of
closed on 2026-12-10 (PR 8920). Hosted probes on main `5e043ae29` pass
`a_rational_walls_plane_three_eps_off_its_edge_certifies_as_mid_wall`
at the default ε (run 49999290986), 1e-6 (49999287567) and 1e-12
(49999283007), and the 12-16 nightly (49857756573) passes it at the
default ε and 1e-12.
