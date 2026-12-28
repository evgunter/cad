---
id: the-carry-misses-a-loft-cap-whose-new-operands-top-is-swung
kind: issue
title: The carry asks an unchanged loft cap's own pair when the new loft's top is swung (28 of 28 asked, 27 of 28 unswung)
status: closed
opened: 2026-12-16
closed: 2026-12-24
priority: P3
cost: M
pr: 10821
---

## Finding

`sweep::all two_new_walls_crossing_refuse_beside_an_operand` (`crates/sweep/tests/two_new_walls_crossing_refuse_beside_an_operand.rs`) finishes a degree-1 loft beside a holding one. The setup:
- The holding loft runs from the notched pentagon `(0,0) (4,0) (4,3) (2,1) (0,3)` to itself shifted by `1/4` in `x`.
- The new loft runs from the same pentagon to a swung top, `(-0.5,3.5) (0.25,-3.5) (6,2.5) (0.25,-3) (3.5,2)`.

The two bottom caps are the same face by every reading of the geometry: one plane, one sense, the same five line edges, ranges and points. Yet the finish asks all 28 of the 7 faces' pairs, the cap's own pair among them. With an unswung top (the pentagon shifted by `1/2`), the same holding loft has the cap's pair carried, and 27 of 28 are asked.

`carry::same_face` (`crates/topo/src/carry.rs`) compares several inputs. Some are geometry, and are equal here: the surface, the sense, the loops and the slots' points, the edge carriers and ranges, and pcurve rows and joints. The others are tier 3's facts on the cap's boundary: each edge's `class` and `edge_run`, each vertex's `vertex_run` and ties, and the face's singular vertices. One of those differs, and which one is not known.
- It is not `vertex_run`. Runs are kept only at a vertex with more than three faces at it, or a tied one (`rest_facts.rs:330-336`), and a loft cap's vertices have three, so both sides read `None`.
- The candidates left are the edge `class` and the edge `edge_run` of the cap's five edges, read against walls that leave the edge at a different angle.

## Why P3

The miss asks a pair the carry could have kept. It costs price, not soundness: the asked pair is decided, never assumed. It was found while re-pinning the row above after main's dihedral checks refused its carvetail fixture.

## Next

Dump `same_face`'s inputs for the two caps (holding against swung) and name the input that differs. Then decide whether that input is a reading of the cap alone, so it should compare equal, or one of the cap against its walls, so the cap is rightly not "unchanged".

**2026-12-22:** the list above, and the count of 27 of 28, are from before
the carry compared the edges' certified error, turn and `on_plane`
(`embedgate/carry-one-source`). An edge's `max_residual` folds in its other
face's, a loft wall here, so it is one more candidate, and one that is
rightly no reading of the cap alone. Measure again before anything else.

**2026-12-24, closed.** Measured again on the gate (`964c5cc40d`), at ε 1e-9,
1e-6 and 1e-12: the cap's own pair is carried and 27 of 28 are asked, as with
the unswung top. It was so on `81f0705b2f` already. Which change ended the miss
was not traced; `embedgate/carry-one-source` is the likely one.
