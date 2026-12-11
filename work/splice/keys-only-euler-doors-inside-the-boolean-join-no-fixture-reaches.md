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
(PR 8653). That fix gave `chord_join::ChordJoiner::rehome_rings`' `In`
arm the band-taking door (`ring_move_minting`), because the keys-only
`Body::ring_move` there refused `PcurveMint { KeysOnly }` where a ring
moved onto a face that owed a re-mint. Its fixture,
`chord_join::sphere_island_rows::a_rowless_ring_re_homed_onto_a_minted_island_is_minted_there`,
reaches that arm with rows owed.

The same PR gave four more sites of the same shape their band-taking
twins, with the run's `tol` threaded from their callers. These are
**unpinned extensions**. Where nothing is owed the band door is the
keys-only door: one `pcurves::site_walks` decides both, and the drop
and the vouch do not read `tol` (PR 8653's review). But no fixture
reaches any of the four with rows owed on the face it writes:

- `chord_join::ChordJoiner::rehome_rings`, the `RingSide::Undecided`
  arm: `strut_in_run` → `Some(true)` → `ring_move_minting`.
- `chord_join::ChordJoiner::place_pending`: `ring_move_minting(ring, to,
  tol)`, which places a pending pierce ring onto the face of the ring
  its join meets. Callers: `boolean::join::bool_connect`,
  `splitting::join::split_connect`.
- `chord_join::ChordJoiner::promote_ring`: `mfkrh_piece_minting`, which
  promotes a null strut's ring to a face. Callers: `place_strut`,
  `join_lone_ring`.
- `boolean::fate::rehome`: `ring_move_minting(ring, new, tol)`, which
  re-homes the rings of a dropped coincident face that a fate cut
  divides. Its caller is `fate`'s chord cut.

## Fix

Build a fixture per site that reaches it with rows owed: a moved ring
or promoted loop whose halves store no row, landing on a face whose rows
are complete on an analytic chart (`pcurves::site_rows_owed`). Use the
shape of the `sphere_island_rows` fixture above, at the site's own
entry. Check that the keys-only door refuses there, that the site
builds, and that the result validates (`pcurves::validate_pcurves`).
