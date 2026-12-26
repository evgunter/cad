---
id: a-crossing-beside-what-two-faces-of-a-rim-share-passes-undecided
kind: issue
title: An opened shell passes two faces that share an edge or a vertex where the embedding question leaves them undecided
status: open
opened: 2026-12-26
---

`rims_clear` (`crates/topo/src/shell.rs`) asks each end of a wall, and each
inner side that ends at an opening, whether it crosses another face. It
refuses an undecided pair that shares nothing. It lets an undecided pair pass
where the two share an edge or a vertex, because clear bodies have many. A
crossing that the question shows is refused in every case.

The kinds seen, all of them on bodies whose volume and mesh are right:

- a flat or round end and the next wall's inner side that share a vertex
  alone, where the inner side has a straight angle at it (beside a step);
- two ends that share a vertex alone and are tangent there: the flat wall of a
  half cylinder opened at its round side, and the end of its flat top;
- a rational patch, the end along a slanted cut, with a face it shares an edge
  with;
- two faces of an opened cone wedge along an edge they share.

The question stops at the first pair of cells it cannot decide
(`AtRefusal::End`, `crates/topo/src/clearance.rs`), so a crossing elsewhere on
such a pair is not looked for either. What would close it: a certificate for
those kinds, or a walk that reads on past an undecided cell.

Survey, 2026-12-25, over 2,238 openings of bars, wedges and random prisms:
163 of 35,222 pairs undecided, on 64 openings. 159 of them share a vertex. The
other 4 were decided at a greater depth.
