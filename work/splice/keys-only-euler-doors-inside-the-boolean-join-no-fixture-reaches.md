---
id: keys-only-euler-doors-inside-the-boolean-join-no-fixture-reaches
kind: issue
title: Keys-only Euler doors inside the boolean join no fixture reaches
status: open
opened: 2026-12-07
priority: P2
cost: M
refs: [a-union-folding-the-handle-onto-the-spouted-teapot-refuses-a-keys-only-mint, 8653]
---


Filed by the SPLICE lane that fixed the teapot's keys-only mint
(PR 8653). That fix gave `chord_join::ChordJoiner::rehome_rings` the
band-taking door (`ring_move_minting`), because a keys-only
`Body::ring_move` there refused `PcurveMint { KeysOnly }` where a ring
moved onto a face that owed a re-mint. Three more sites inside the
boolean join have the same shape: a keys-only Euler door, with the run's
`tol` in reach of their callers. No fixture reaches any of them with
rows owed on the face, so they are left as they are:

- `chord_join::ChordJoiner::place_pending`: `body.ring_move(ring, to)`,
  which places a pending pierce ring onto the face of the ring its join
  meets. Callers: `boolean::join::bool_connect`,
  `splitting::join::split_connect`.
- `chord_join::ChordJoiner::promote_ring`: `body.mfkrh_piece(ring)`,
  which promotes a null strut's ring to a face. Callers: `place_strut`
  and `join_lone_ring`, both holding `tol`.
- `boolean::fate::rehome`: `body.ring_move(ring, new)`, which re-homes
  the rings of a dropped coincident face that a fate cut divides. Its
  caller (`cut`'s chord arm) holds `tol`.

Each refuses `KeysOnly` exactly where its band-taking twin would write
the face (`pcurves::site_rows_owed`): a moved ring or promoted loop
whose halves store no row, landing on a face whose rows are complete on
an analytic chart. In the teapot, a spline section image on the belly's
sphere left a ring like that.

## Fix

For each site, build a fixture that reaches it with rows owed: a sphere
or cylinder face, rows minted, holding a rowless ring or strut, at the
door's own entry (the shape of
`chord_join::sphere_island_rows::a_rowless_ring_re_homed_onto_a_minted_island_is_minted_there`).
Check that the keys-only door refuses there, then give the site its
`_minting` twin (`ring_move_minting`, `mfkrh_piece_minting`), with
`tol` threaded from its caller.
