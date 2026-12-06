---
id: a-path-sweep-refuses-a-one-segment-loop
kind: issue
title: path_sweep refuses a loop of one segment (a circle section): the chain door has no full-turn lamina leg
status: open
opened: 2026-12-05
priority: P3
cost: M
---


## Finding

`sweep::path_sweep` refuses with `PathSweepError::FullTurnLoop`
(`crates/sweep/src/path_sweep.rs`, `path_sweep`'s full-turn check before the slabs) when a profile loop is a single
closed segment, such as a circle section. Such a loop has no vertex to
strut from, so the lamina has to be laid as a full-turn seam
(`swept::lay_lamina`'s `full_turn` hook, which extrude uses). The chain
door does not yet carry that seam through a turn leg's mint, so a round
pipe along an L does not build. The refusal is loud and names the loop.

Signed (PYDOOR chain-sweep lane, PR 8475).
