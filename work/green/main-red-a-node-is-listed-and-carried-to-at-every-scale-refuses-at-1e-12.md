---
id: main-red-a-node-is-listed-and-carried-to-at-every-scale-refuses-at-1e-12
kind: issue
title: Main red (1e-12 row): spline_implicit::node_rows::a_node_is_listed_and_carried_to_at_every_scale refuses the 78° node at 100 on ssi_tube_transversality_straddle
status: open
opened: 2026-12-12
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
