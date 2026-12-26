---
id: the-345-wedges-edge-witness-refuses-three-runs-since-pr-10097
kind: issue
title: The 345 wedge's edge witness at 1e-6 refuses three of its six runs since PR 10097's probe step
status: closed
opened: 2026-12-23
priority: P2
cost: M
closed: 2026-12-26
---


## What

`sweep::all near_tangent_pierce_poses::the_edge_and_twin_witnesses_build`
(`crates/sweep/tests/near_tangent_pierce_poses.rs:609`, fast set) pins the
witness `(1e-6, "w345", 1, 11.7, -1e-7, 5)` (`:166`) to build at least five
of its six runs. Since PR 10097 it builds three. The three prism-first runs
(`prism ∪ cube`, `prism ∩ cube`, `prism ∖ cube`) refuse, and none builds a
wrong body. The row is pinned red at 1e-6 at main's reading (`:621`).

- At PR 10097's parent `3ae875e31c` all six build.
- At PR 10097's merge `1ec8ee4011` the three refuse
  `CurvedPierceUnsupported { operand: B, face: FaceKey(1v1), edge: EdgeKey(15v1), .. }`.
- On main `70f4e36be7` they refuse
  `Escalated { decision: Crossing(OnEdge), .. predicate: Some("bool_contact_vertex") }`,
  margin `9.625625370324187e-6`, inside the band `[1e-6, 1e-5)`. Which later
  merge moved the refusal is not bisected.

## Why

PR 10097 took the stretch's probe step from `escalate/4` to `29/128` of the
escalation (`crates/geom-brep/src/curve_face/stretch.rs:67`) and counted the
halvings by the doublings. Its body says a run ends within `escalate/4` of
where it did, and lists the definite decisions that moved on thirteen editor
witnesses; it ran no sweep test and names no build that stops. The pose is
unchanged, so this is a capability the kernel lost, not a reading of a new
input. Untraced guess: a stretch that used to reach past the pierce now stops
short of it, so the crossing is left to a reader that refuses it.

## Fix

Trace which stretch on the pose reads differently between `3ae875e31c` and
`1ec8ee4011`, and make the run end where it did, or show the refusal is the
input's at this ε and re-bless the witness with that reason. Unpin the row
when it builds five again.

## Reproduce

    CAD_TOLERANCE_EPS=1e-6 cargo test -p sweep --test all -- --exact \
      near_tangent_pierce_poses::the_edge_and_twin_witnesses_build

Bisected locally (GREEN, lane B), first-parent merges from `f66c6a7e28` to
`7f0c81b154`.

**2026-12-25 (BOXFINISH):** it builds on main `77cf03df235` at 1e-6: the row runs green under its pin, which
fails it for that (`near_tangent_pierce_poses::the_edge_and_twin_witnesses_build`, "and it passed"). Which merge
brought it back was not looked for. The pin can come out.

## Closed (2026-12-26): builds again since PR 10816

The witness builds its runs at 1e-6 again, so the pin on
`the_edge_and_twin_witnesses_build` passed and went red ("… and it passed")
in PR 11270's kernel job. Bisected locally over first-parent merges from the
12-25 nightly's `977a256b55`: still pinned at `1184617e4c2`, passing at
`46556a5b3c1`, SPLICE's PR 10816 ("the face's boundary on a joined run is the
span's meeting"), whose refusals for a run ending in a side's gap moved. The
pin is off in PR 11270 (GREEN, lane A), and the row runs as written at every
ε. Nothing of PR 10097's probe step was traced; the build came back by
another door.
