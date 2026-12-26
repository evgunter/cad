---
id: the-intersection-search-does-not-use-the-box-tree
kind: issue
title: The intersection search does not use the box tree, so it visits cells that cannot meet
status: open
opened: 2026-12-23
priority: P3
cost: H
---

## What

C10 (`crates/geom-brep/README.md:654`). The boolean, the census,
clearance and picking drop pairs through `crates/bvh`; the search (C3)
does not. By C10 the answer would not change, only the time taken.

It costs time and no answer, and how much time has not been measured,
which is why this ranks below P1.

## Done when

The search drops its cells through the tree, with the answers
bit-identical and the saving measured.
