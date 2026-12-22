---
id: a-free-standing-validated-segments-unit-direction-need-not-point-at-its-vertex
kind: issue
title: A free-standing ValidatedSegment's recorded direction is a unit by type but need not point at its vertex: SegmentKind's fields are public
status: open
opened: 2026-12-05
priority: P3
cost: M
---


Left by `boxfinish/unit-vec2`, which made every recorded direction a
`geom_core::UnitVec2` (PR 7384's second review: "every field of
`ValidatedSegment` and `SegmentKind` is public, so another crate can
write a free-standing segment whose director has length 5"). The
length is now unwritable: a director or radial is a `UnitVec2`, whose
makers are each a unit at every scalar. What another crate can still
write is a unit that does not point at the vertex it names: a
`SegmentKind::Arc` whose radials are not `(vertex − centre)/radius`, or
a `SegmentKind::Line` whose director is not the chord's. It cannot
enter a `ValidatedLoop` (whose fields are private), but `sweep` builds
its traversals out of free `SegmentKind` values (`swept::Traversed`:
`half_turn`, `part`, `continued`), and `register_placed_carrier_ends`
states that the placed carrier at 0 is `place(centre + radius·radial)`,
which is a property of the segment's own consistency, not of the
radial's type.

Readers outside `profile`: `sweep::swept` (the traversal, its three
builders, `sketch_direction`), `sweep::loft::segment_pieces` (a
sub-arc's radials, `Arc2::radial_from`), `editor-core`'s
`mate::reach` (an arc's start radial squared into a frame) and
`pncad`'s re-export. Closing the fields needs `SegmentKind` builders
for those three traversals, each beside the identity that makes its
radial point at its vertex; what a line records is the line-directions
unit's (`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`).

## The turn beside the sweep (PR 8365, 2026-12-06)

The same public fields let any crate write a
`SegmentKind::Arc { arc, turn, radials }`, a `ValidatedSegment` or a
`BlendArc` (which copies the variant's three fields) whose `turn`
disagrees with `arc.sweep`'s sign. None enters a `ValidatedLoop`,
whose fields are private. `geom_core::Arc2::angle_swept` catches a
disagreeing pair in a debug build (`Arc2::debug_assert_turn`) and
reads it silently in release. The repair is the one this row already
asks for: the fields private, the pair made only by the classifier.
