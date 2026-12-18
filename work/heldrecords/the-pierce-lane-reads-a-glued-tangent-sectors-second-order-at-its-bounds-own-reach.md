---
id: the-pierce-lane-reads-a-glued-tangent-sectors-second-order-at-its-bounds-own-reach
kind: issue
title: The pierce lane, and a bound a glued touch holds on first order, still read a tangency's second order at the bound's own reach
status: open
opened: 2026-12-18
---


Found by the class sweep of `heldrecords/tangent-lump-shared-run`
(2026-12-18), which levers a glued tangency's sector readings at the two
faces' shared run off the locus (`geom_brep::shared_run`, tier 3′'s
three-arm rule): the tangent lump, the coincident-record descent
(`recl.rs`, `recl_sectors`), and the first-order bound reading against
a face glued `Tangent` (`sectors::side_read` through
`sectors::touch_side`, at `pair_search`, `flank_keys` and the line
cone's membership in `recl.rs`). Two readings of the same class were left
as they stand. Neither is measured: no pose has been built where either
reads a side, or refuses, that the shared run would not.

## Sites

- **The pierce lane** (`vtxfac.rs`, the vertex-on-face sectors loop):
  a piercing sector's end bound against the pierced face reads its own
  curve's departure (`sectors::departure_code`) and, failing that,
  `sectors::pierce_side` charged at `datum.lever.within(<the bound's
  reach>)`. Where the sector's face is glued `Tangent` to the pierced
  face, a bound tied with it at first order reads the touch's second
  order over the bound's own reach, not the faces' shared run. The
  tangent lump there (`vtxfac.rs`, the flat-sector loop) already levers
  at the run.
- **A bound the touch holds on first order** (`sectors::side_read`'s
  fall-through to `charged_read`, and the line cone's `sheet_side` in
  `recl.rs`): where the touch reads the bound on the locus, or reads it
  in band at a Zero run, `touch_side` answers `FirstOrder`; its curve's
  departure then holds in band, and the reading goes on to the
  first-order path, whose tie descends (`bound_side::Tie::descend`) at
  the bound's own reach and may still refuse in band there. In the rods
  row's poses (editor-core
  `union_fold_face_face_touch::two_rods_touching_along_a_ruling_build_at_every_seam_phase`)
  the descent does not refuse, so nothing reads it yet.

## Owed

Build a witness for each: a sector glued `Tangent` to the face it
pierces, its bound tied at first order, whose second order at the shared
run is in band (or not read) while at its own reach it is definite.
Then lever it at the touch's arm (`sectors::TangentTouch`), or show why
the reading is not the touch's.

## 2026-12-18 — a true-Zero bound's departure against the absent face reads definite

On the designers' probe (branch `heldrecords/design-zero-run-A`,
`0a148defb`), with a true-Zero bound held `On`, 14 of the two rods'
16 true-Zero bounds (editor-core
`union_fold_face_face_touch::two_rods_touching_along_a_ruling_build_at_every_seam_phase`)
were then decided `Out` by the line cone's `departure_side`. That reading
is levered at the bound's own reach, against the carrier of a half-wall
that does not lie beside the bound. PR 9565 now has the membership
abstain there. The interim callers
(`a-zero-run-bound-holds-on-where-its-reader-cannot-reach-the-neighbouring-cell`)
still read that departure as a stand-in.
