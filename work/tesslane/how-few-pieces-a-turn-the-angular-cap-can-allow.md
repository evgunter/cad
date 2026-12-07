---
id: how-few-pieces-a-turn-the-angular-cap-can-allow
kind: issue
title: How few pieces a turn the angular cap can allow: 8 has no derived reason, and the least N the structure tolerates is not measured
status: open
opened: 2026-12-07
priority: P2
cost: M
design: true
refs: [8683]
---


Ev, on PR 8683 (2026-12-07), having asked what the reason for 8 was: "merging now and then looking to decrease N sounds good!" This row is the second half.

## What is known

- **8 has no derived reason.** The step was "capped at π/4" in the mesh crate's first commit (`b525c4e8bbf`, 2026-07-20) with none given. The constant's doc (`f9b4b4efe5a`, 2026-08-20) gave two: unwrapping a periodic chart by continuity along the boundary walk, and a closed rim of at least 8 chords. The number itself was never put to Ev.
- **What rests on a piece's width, as far as read (not measured):** unwrapping needed a step under half a turn, and its walk is deleted by unit 6; `join`'s foot read needs a side under half a turn and tests for it; a vertex seen at both ends of a period needs lattice columns between its copies (`trimmed::repeat_columns`); a closed rim has to be a polygon. Each of those is met at 3 or 4 pieces a turn.
- **`[mesh.sizing]` asks for the coarsest mesh the promises allow.** N is how coarse a round thing gets when δ asks for nothing: at 8 a cylinder under a huge δ is an octagonal prism, at 4 a square one.
- After the angular cap's unit, N is one constant (`sizing::PIECES_PER_TURN`), and the cap follows from it as turn·(N + 1)/N².

## What is not known

The least N the certificates (`cert.rs`), the sphere's cell-shape argument and the fold reads tolerate, and what a coarse-δ mesh at a smaller N looks like in the tour and the viewer.

## First step

Measure, do not argue: the `mesh` and `sweep` meshing suites and the tour at N = 6, 4 and 3, listing every failure that is not a count moving (a refusal, a certificate failure, a fold, a mesh not closed or not within δ), with what it rests on. The cap unit's lane was asked for a first pass at N = 6 and 4 on `mesh`; its section goes here. Then the value is Ev's: an `[ev]` PR with the measured floor and frames at the candidates.
