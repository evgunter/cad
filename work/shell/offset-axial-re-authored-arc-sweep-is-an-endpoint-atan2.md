---
id: offset-axial-re-authored-arc-sweep-is-an-endpoint-atan2
kind: issue
title: offset_axial re-authors a moved sketch arc's sweep as atan2 of its endpoints, folding past a half turn
status: closed
closed: 2026-12-09
opened: 2026-10-02
priority: P2
cost: E
---


Found in PATHS 5b's hit list (#3774, `store-constructed-carriers`).

`crates/topo/src/offset_axial.rs`, in the declaring pushforward's
re-authoring of a `PlacedSegment` arc (the `SketchSegment::Arc` arm), sets
`sweep: u.perp_dot(v).atan2(u.dot(v))` with `u = a − centre`,
`v = b − centre`.

Two problems follow from that spelling:
- `atan2` returns (−π, π], so a source arc turning more than a half turn
  is re-authored as its complement the other way round. Nothing reads the
  source's own sweep or turn.
- D1 says downstream re-inspection of arc geometry uses the stored carrier
  data, never endpoint `atan2`. The sweep here is re-derived from the moved
  endpoints rather than carried from the source segment. A rigid move keeps
  the signed sweep, so `arc.sweep` of the source is available as it is.

The `radius` is the moved circle's, the centre is its centre flattened,
and the endpoints are moved. The fix that suggests itself is to carry the
source arc's `sweep` (negated only if the move reverses orientation).
Whether the move can reverse orientation is the owner's call.

- 2026-11-02 — moved from OFFSET to SHELL by `git mv` when OFFSET merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and OFFSET had fallen far under it).

## Closed

Already fixed on main. `crates/topo/src/offset_axial.rs`, `reauthor`'s
`SketchSegment::Arc` arm, no longer takes the endpoint `atan2` as the
sweep: it hands it to `keep_turn` with `covered` (the source arc's
`was.sweep` times its range's span), which reads the subtended angle
nearest the turn the replaced edge covers. A source arc past a half turn
therefore keeps its side of the cut, as the row asked.
