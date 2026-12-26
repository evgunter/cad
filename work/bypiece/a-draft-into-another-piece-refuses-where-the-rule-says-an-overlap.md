---
id: a-draft-into-another-piece-refuses-where-the-rule-says-an-overlap
kind: issue
title: A draft that leans a wall of one piece into another refuses Interfere where the rule says an overlap
status: dispatched
branch: bypiece/draft-by-piece
opened: 2026-12-25
priority: P1
cost: H
---


## Finding

A draft turns a wall about its neutral line, so on one side of the line it adds
material. Material that an operation adds to one piece and that overlaps
another is a finding and no refusal (`docs/DESIGN.md` `[topology.tiers]`). The
draft refuses `Interfere` instead.

Two blocks `[0, 1]³` and `[1.05, 2] × [0, 1]²`, assembled; the wall at `x = 1`
of the first drafted by 0.2 about the plane `z = 1`, so that its foot leans
0.2 out and 0.15 into the second. `draft(p ⊔ q)` refuses, and `draft(p) ⊔ q`
builds and says the overlap. The probe is `a_draft_into_another_piece_says_so`
on `bypiece/review-11151-295fb1c4`
(`crates/editor-core/tests/review_11151_probes.rs`).

## Owed

The draft reads its self-interference within a piece, reads the cells it made
once against the other pieces, and states the material it adds
(`topo::AddedMaterial`) as the blend does.
