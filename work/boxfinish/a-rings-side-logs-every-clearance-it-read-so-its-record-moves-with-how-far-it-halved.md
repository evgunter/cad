---
id: a-rings-side-logs-every-clearance-it-read-so-its-record-moves-with-how-far-it-halved
kind: issue
title: A ring's side logs every clearance it read, so over a box its record moves with how far it halved, and it keeps escalations it answered past
status: closed
opened: 2026-12-23
priority: P1
cost: M
closed: 2026-12-23
branch: boxfinish/a-rings-side-is-recorded-once
pr: 10041
---

Found while fixing `a-rings-ray-parity-counts-a-wide-chart-coordinate-as-below-the-ray`; stacked on that PR.

`ray_parity_as` (`crates/topo/src/chain_parity.rs`) decides each piece's clearance on the open frame, in each channel and
again for each half. So the record of one side depends on how far the reading halved:

- **Measured**, on the outline `(0, 0), (10, 0), (10, H), (0, 5)` asked at `(3, 2)` at `f64`: `In` with 12 verdicts at `H = 3` and `In`
  with 16 at `H = 1`. A leaf whose members halve differently from the witness parts from it though every side agrees.
- **Measured**, at `H` in `[1, 3]` asked at `(12, 2)`: `Out`, decided by one channel, with 2 escalations of the other channel left on
  the frame, so a leaf bisects on a question that was answered.
- The merge's role pass (`merge_faces.rs`, `curved_outline_ring`) reads every slot, so a slot that does not settle leaves its
  escalation beside the slot that placed every ring.

**Fix** (settled with the BOXFINISH orchestrator, 2026-12-23): the reader door (`geom_core::k_stats::read_in_turn`, ERROR-DESIGN E6),
one recorded side per query, the two channels and the halving its attempts. It moves `f64`'s record, so the pins it moves are
listed with the change. The shifts are not attempts: each is a question of its own.

## Closed

Every query of `ray_parity_as`, the spline trim's included, is one question through the reader door (`chain_parity.rs`,
`read_side`): `ring_place_side` and `spline_trim_side` hold a side once, whatever the reading halved, and an answer drops what the
reading kept in band. A ring's sample point is picked outside the log (ledger row F59). The merge asks each slot one question
(`ring_place_outline`): two slots cannot both place every ring (`curved_outline_ring`'s doc has the argument), so a slot that does
not settle is answered by the one that places them. Where no slot does, one escalation stays.
