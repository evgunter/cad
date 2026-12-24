---
id: a-face-inward-direction-is-spelled-in-five-places
kind: issue
title: The direction into a face from its half-edge (N × τ) is spelled at five sites beside stands::inward
status: closed
opened: 2026-10-27
closed: 2026-12-24
priority: P3
cost: E
---

Found by PR 5808's style review.

The direction into a face from a half-edge of it, `N × τ` (`N` the
face's outward normal at the point, `τ` the half-edge's tangent), has
one home, `crates/topo/src/stands.rs` `inward`, and is spelled again by
hand at:

- `crates/topo/src/boolean/slit.rs` `walls_inside` (`normal.cross(dir)`);
- `crates/topo/src/side_reader.rs` `edge_frames` (`normal.cross(tau)`);
- `crates/topo/src/chord_join.rs` (`normal.vec().cross(tangent)`, in the
  ring-side reading near `join_lone_ring`, and
  `quadric.outward(q, sense).cross(travel)`).

`boolean/reduce.rs` `sheets_part` calls `inward`. Each site also
re-derives `τ` from the carrier and negates it for `he_minus`; a helper
taking the half-edge would hold both.

## Slate triage

2026-11-01: moved from `work/cleave/` by CLEAVE's split on its semantic seams (Ev, in chat: CLEAVE measured 114 budget points against 30). ONEREAD holds the boolean questions read by two homes; id and body unchanged. (CLEAVE orchestrator)

Moved from ONEREAD to HONEONE on 2026-11-20, by `git mv`, when ONEREAD merged into HONEONE: ONEREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEONE carries.

## Closed (2026-12-24, tracker clean-up): merged into `into-a-face-is-spelled-n-cross-t-four-times`

Same fact, same home (`stands::inward`) and overlapping sites. The survivor lists the ones that remain.
