---
id: injective-folds-a-faces-in-chart-normal-through-a-sign-four-ways
kind: issue
title: injective.rs spells 'the face lies left of the traversal about the outward normal' four ways, two folding a ±1 into an in-face normal
status: closed
opened: 2026-11-14
closed: 2026-12-24
priority: P3
---


## Finding

Found by the review of TESSLANE's sense-door unit (`tesslane/sense-door`),
2026-11-14. Filed beside
`main-red-injective-rs-folds-the-face-sense-by-hand`.

`crates/topo/src/injective.rs` spells "the face lies left of the traversal
about the outward normal" four ways:

- `present_plane`: `let s = if b.sense { 1.0 } else { -1.0 };`, the
  quarter-turn sign for a line edge's chart direction.
- `present_plane_corner`: `let s = at(if b.sense { 1.0 } else { -1.0 });`
  then `bv = [-a[1] * s, a[0] * s]`, the edge's in-face normal.
- `present_plane_vertex`: `let s = if b.sense { 1.0 } else { -1.0 };` then
  `n = [-tau[1] * at(s), tau[0] * at(s)]`, commented "the traversal turned
  a quarter, by sense, about the outward normal".
- `face_side`: `Some(if sense { side } else { -side })`.

Two related reads come at the same rule another way:
`left_is_above(..) == piece.boundary.sense` (at two sites) here, and
`pcurves::singular_turn`'s `if above == sides.sense { 1 } else { -1 }`.

The middle two fold a `±1` from the bit and multiply it into a 2-D chart
vector, the edge's in-face normal. That is a normal folded through a sign,
which is the shape the fold census's doc lists as invisible to it. They sit
in a file that already reads `crate::face_normal::chart_outward_normal` for
its 3-D normal (`Presented::shared_normal`). topo's fold census
(`face_normal::tests::no_source_file_folds_the_bit_by_hand`) sanctions all
three `1.0` sites as chart scalars, on the precedent of `present_plane`'s
entry.

## What closing it takes

The owner decides whether "the face's side of a traversal, in a plane's
chart" wants a door: one function taking the bit and a chart direction and
answering the in-face normal or the side. If it does, the four sites read
it, and the census's three `injective.rs` `"1.0"` entries leave `sanctioned`
(and `"side"` if `face_side` moves too). If not, say why the sign is a chart
scalar at each point of use.

## Routed (EMBED, lane embed/winding-rule, 2026-11-17)

The same six sites are EMBED's `injective-spells-the-chart-winding-rule-by-hand`,
done in PR 7071:

- **The orientation:** each site reads the side from
  `geom_brep::PolygonOrientation`. The home answers the folded forms itself
  (`to_interior`, `interior_is_on`), so no site in `injective.rs` negates a value
  under the bit or under `interior_is_left`.
- **The turn:** the left-of-traversal turn is one function, `left_turn`. It is read
  by `toward_face` (a line edge's in-face normal), `face_side` (an iso edge's side
  on its held axis) and `left_is_above` (a graph's side as a boolean).
- **The census:** its four `injective.rs` entries are struck, and it now also keys
  on `interior_is_left`.

## Closed (2026-12-24, tracker clean-up): fixed

By PR 7071, as the section above says. Checked: `left_turn` is the one turn in `crates/topo/src/injective.rs`, and no `if b.sense { 1.0 }` fold is left there.
