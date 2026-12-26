---
id: a-shell-of-fine-facets-refuses-at-a-corner-whose-planes-nearly-share-a-line
kind: issue
title: A shell of fine facets refuses at a corner of three planes that nearly share a line
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found beside `a-body-refuses-where-two-of-its-faces-are-not-decided-to-lie-on-one-surface-or-two` (on main).

## The finding

A shell of a faceted cone, 2 mm in radius and 5 mm tall at ε = 1e-6,
refuses at a corner of its base, where two neighbouring facets and the base
meet:

- 60, 100 and 200 facets: in the band (`OffsetTogetherRead::Corner`, at
  about 2ε to 7ε);
- 400 facets: `TogetherCorner`, "no triple of the planes here resolves this
  corner".

A cylinder and a countersink of 100 facets refuse the same way. The cone of
60 has no undecided neighbours and builds on every branch, so this is no
consequence of leaving such a pair two; finer ones only meet it more surely.

The apex of the cone is where the reading costs more than it must:
`solve_planar_corner` (`crates/topo/src/offset_together.rs`) takes the first
well-conditioned triple in orbit order, and returns at the first triple that
reads in band. At a corner of many planes a later triple may well be
decided, so the refusal there is of a triple and not of the corner. Read
the triples that are decided before refusing.

At a base corner there are three planes and one triple, and the offset point
is well placed across the facets' edge but not along the crease between the
two facets. Whether that is a refusal is a question for the design: the
offset body wants *a* vertex there, within ε.
