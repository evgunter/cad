---
id: one-plane-and-wall-read-at-two-reaches-store-two-statements-of-one-locus
kind: issue
title: One section read at two reaches stores two statements of one locus, which the readers of same_content read as two conics
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Filed by `conic/anchor` (PR 9159), from both reviews (r1 n5, r2 NOTE-2).

A section held on its arc is anchored where its construction puts it:
a cylinder's tilted section at its point level with the reach's pivot
(`TiltedSection::level_with`,
`crates/geom-brep/src/intersect/tilted_section.rs`), a cone's at its near
vertex. Since PR 11604 the long ellipse of two equal cylinders is held so too,
by `cylinder_cylinder_section` and the section value alike; their short one is
held at a node, which no reach moves but by rounding. So one plane and wall read at two reaches store two
statements of one locus, one anchor apart, and `Curve3::same_content`
(never one locus, by its doc) reads them as two conics.

## The numbers

- r1's probe: one plane and cylinder read at two reaches `0.37r` apart
  are not `same_content` in 1,628 of 2,028 poses.
- The 1,152-split scan
  (`sweep/tests/self_intersection_proves_injectivity.rs`,
  `a_splits_section_is_one_ellipse_through_the_wall_and_one_or_two_arcs_through_a_cap`):
  of 111 cap cuts whose two arcs are minted from one section, 10 now
  store two statements of one locus (every point of one on the other to
  `1e-13` of level and height, asserted there). No split of the 1,152
  refuses, and the cone-split embedding rows
  (`a_split_cone_holds_through_its_wall_and_out_through_its_cap`) read
  `Embedded` as before.

## Consumers

`topo/boolean/edge_join.rs` (~1471), `region.rs` (~711), `attach.rs`
(~443), `injective.rs` (`one_stated_conic`, ~11288; its lift fallback
compares derived centres). No wrong reading and no refusal has been
shown: P3. Raise it if one consumer reads two statements of one locus
wrong (P1) or refuses where one statement builds (P2).

## What is owed

Either the anchor is a function of the locus alone (a choice every
reach makes alike), or the consumers compare loci, not statements.

## The split's instance is cured (PR 10682, 2026-12-24)

A split's chords on one wall face now take the section that its pairing
read over the whole face, where each chord read it again over the face as
earlier chords had left it. In the 1,152-split scan all 111 cap cuts with two
arcs store one statement. What is left is the rest of this row: two readers
of one plane and wall that share no reading (the Boolean's chords, two
faces on one wall, two operations).
