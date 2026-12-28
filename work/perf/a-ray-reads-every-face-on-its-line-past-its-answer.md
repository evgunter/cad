---
id: a-ray-reads-every-face-on-its-line-past-its-answer
kind: issue
title: a ray reads every face on its line, past the crossing that answers
status: open
opened: 2026-12-24
priority: P2
cost: M
---

A point-in-solid ray over a selection with face boxes
(`QueryFaces::along`, `crates/topo/src/solid_contain.rs`) reads every face
whose box its line meets, though its answer is the first nonzero running
count (`Crossings::first_count_as`). The first direction of the schedule
is `+x`, so a question asked inside a plate runs along a whole row of
holes: with 10 in the row it reads 21 faces, with 40 it reads 81.

The tree hands each box's least advance (`bvh::RayCandidate::t_enter`), so
the nearest few could be read first and the rest only where the count has
not turned before the next box is entered. What has to be shown: a
crossing before that advance does not turn on a face left out past it,
which the pad gives, and an edge between a face read and one left out is
then clear only up to that advance.

It is small today: the rays of the 99-hole cut's 8 questions are under 1%
of it.
