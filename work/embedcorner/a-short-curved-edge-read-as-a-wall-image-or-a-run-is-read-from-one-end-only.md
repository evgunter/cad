---
id: a-short-curved-edge-read-as-a-wall-image-or-a-run-is-read-from-one-end-only
kind: issue
title: A short shared curve read through a corner by a torus wall image, or as one run with its other edge, is read from that corner alone: its far end in the cell refuses
status: open
opened: 2026-12-15
priority: P3
cost: M
---


## Finding

Filed by `embedcorner/curved-far-corner` (PR 9420), the §5 sweep's
residue. That PR reads a short shared curve `E` from both its corners
where the curve is read alone through its corner `V` and continued past
both ends (`injective.rs` `far_through`, asked from `present_curved_as`
and read in `graph_read`). Two other readings of a curve through a corner
still stop at `E`'s other end `V′` when `V′` is in the cell:

- **A torus's wall image** (`present_wall`, `Reading::Wall`): it continues
  the wall past `V` alone (`through_of`) and reads the corner's other edge
  by `leaves_graph`. A cell holding `V′` too refuses `Local` at every
  depth that holds both.
- **One run through `V`** (`graph_read`'s run arm, `line_onward` /
  `curve_onward`): where `O` is not decided onto `E`'s face side, `E` up to
  `V` and `O` past it are read as one run. `far_through` reads only the arm
  where `O` is read alone (`run.is_some()` refuses), because past `V` the
  curve's continuation bounds nothing on the run's far side. A run's
  version would read `O′` from `V′` against the run's graph instead.

No witness reaches either: no measured body holds a cell with both ends of
a short wall image, or of a short curve whose corner is a run. A fix is
owed only when one does.

The far reading's refusal where `O` is a run (`run.is_some()` in
`graph_read`) is defence, not a missing pin. Both reviews of PR 9420
found it reached, by the needle's planes and by a reflex corner read from
`V′`. With it dropped, every such case stays `Local`: the run arm
re-clears its grown `R` admitting no far end (`clear(.., None, None)`),
so `O′` is a wall beside that does not end at `V`, and the run arm
refuses it. A run's own far reading would have to admit `O′` in that
re-clear, and that is the change a row for it would pin.

**`far_read`'s cost, unmeasured.** `far_read` keeps a corner at the end of
a shared curve from being typed `Structural` wherever a reading from the
curve's other end might hold. It does not ask whether any cell holding
both ends reads it. Where none does (`O` decided a run at `V`, the far
corner decided reflex, a curve too long for one graph), the corner is
`Local` at every depth and the walk splits to its depth floor there,
where before it was refused `Structural` at once. In the needle every
corner `far_read` kept from `Structural` was in a cell holding the far
end (PR 9420's first review). The tour walk was not re-measured.

## Merged from `present-walls-refuses-the-read-wall-images-far-end-in-reach` (2026-12-24)

The torus wall image is `present_walls`: it reads a torus corner of two wall images as one
run, and its reach admits the corner's vertex alone (`only(.., &[c.vertex])`). A fix would
read `E` up to `V′` and `O′` onward, a run of three (`curve_onward`'s shape). To find a body
first: a ring torus cut so that a spiric oval's arc between two vertices is a rounding long.
No census witness reaches it.
