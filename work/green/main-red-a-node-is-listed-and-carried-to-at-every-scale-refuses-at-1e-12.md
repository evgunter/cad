---
id: main-red-a-node-is-listed-and-carried-to-at-every-scale-refuses-at-1e-12
kind: issue
title: Main red (1e-12 row): spline_implicit::node_rows::a_node_is_listed_and_carried_to_at_every_scale refuses the 78° node at 100 on ssi_tube_transversality_straddle
status: closed
opened: 2026-12-12
closed: 2026-12-24
---


Filed by ONEROUND's U1 (PR 9010's fix pass, 2026-12-12), from the
review of PR 9010 (its NOTE 1), reproduced by the lane on both trees.

`geom-brep`
`pair_section::spline_implicit::node_rows::a_node_is_listed_and_carried_to_at_every_scale`
fails at `CAD_TOLERANCE_EPS=1e-12` (47 s) on `origin/main` at
`991ad00ba9` and on PR 9010's branch, with the same text:

    the 78° node at 100: refuses its chain at 1e-12:
    Err(Escalated(Indeterminate { margin: MarginDiag(Enclosure { lo: -348.35069087875013,
    hi: 260.3027128134271, ... }), band: Band { zero: 1e-12, escalate: 1e-11 },
    predicate: Some("ssi_tube_transversality_straddle") }))

(`crates/geom-brep/src/pair_section/spline_implicit/node_rows.rs`, the
assertion at line 985.) No row under `work/` named the test before this
one. The 1e-12 rows run at the nightly, so this is a main red there. Owed:
which merge turned it red, and whether the 78° node at scale 100 is a
pose the tube's transversality should carry at 1e-12 or one the row
should not ask.

- 2026-12-18 — (ONEROUND, PR 9012) Seen by that PR's review on its merge base `1f9a978fd8` and its head `18c112b21f` alike at `CAD_TOLERANCE_EPS=1e-12`: the same panic at `node_rows.rs:985` and the same enclosure `[-348.35, 260.30]`. PR 9012 touches neither the row nor what it reads; it names this row as an inherited red.

- 2026-12-22 — (SECTARMS, `sectarms/spline-node-at-rest`) The row passes at `CAD_TOLERANCE_EPS=1e-12` on main at `cef6ddf28` (48 to 56 s, debug), and the 78° node at 100 is carried there with every arc's chord certifying at rest, which `a_carried_node_arcs_chord_certifies_at_rest` now asks at that ε too. Which merge turned it green was not looked for. Left for GREEN to close.

## Closed (2026-12-24, tracker clean-up): fixed

SECTARMS measured the row passing at 1e-12 on main `cef6ddf28` (2026-12-22; its note is above) and left the closing to GREEN. The two rows on this test close together.
