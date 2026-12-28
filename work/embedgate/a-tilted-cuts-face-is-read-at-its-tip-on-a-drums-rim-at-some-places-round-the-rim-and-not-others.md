---
id: a-tilted-cuts-face-is-read-at-its-tip-on-a-drums-rim-at-some-places-round-the-rim-and-not-others
kind: issue
title: A tilted cut's face is read at its tip on a drum's rim at some places round the rim and not others, so the bigger side of a cut drum refuses Departure at most of them
status: closed
opened: 2026-12-24
closed: 2026-12-28
priority: P1
cost: M
---


## Finding

The unit drum, `z` from 0 to 1, cut by a plane through `(cos φ, sin φ, 0)`
that leans `ψ` off the wall. The bigger side is refused at rest,
`Uncertified { arm: Departure }`, wall `3v1` against cut face `8v1`, at most
places round the rim. The body is valid. The budget-runs lane found it.

Of twelve places (φ from 0.05 to 3.02 in steps of 0.27), `f64`, default ε:

| ψ | finish |
|---|---|
| 1e-1 | 8: φ 0.59 to 2.48 |
| 1e-2 | 1: φ 0.32 |
| 1e-3 | 2: φ 0.05 and 0.32 |

φ 0 finishes at all three, and φ 0.4 at 1e-2 and 1e-3. A finished body asked again at six turns
answers the same at each of the eleven places. At ψ 1e-5, φ 0 and 0.4 are
certified as built and refused after one turn.

## Trace

The cut touches the lower rim at one point, the tip `V`. The rim is a circle
from `V` back to `V`, and the two arcs of the cut's ellipse end at `V`. The
wall comes to `V` from both sides, with two horns there.

- **The wall is read at `V` nowhere,** in the bodies that finish as in those
  that do not (ψ 1e-2, φ 0.4 and 0.86): `present` answers `Structural` for
  every cell of it that holds `V`.
- **The pair is certified where the cut's face is read there.** At φ 0.86 that
  face is `Local` in the smallest cells too. Both tries end at
  `graph_read`'s step 1, `monotone_run`, on the ellipse's arcs.
- **It is not the cylinder's horn.** With that reading switched off
  (`parallels_are_lines` false) φ 0, 0.4 and 0.59 finish all the same.

Not known: why `monotone_run` declines at one place and not another. The cut
face's chart axes lie differently against the ellipse from place to place and
keep their lie when the body is turned, which fits the table, but was not
tested.

Two fixes would each do: the cut's face read at `V` wherever its axes lie, or
the wall read there as its two horns
(`embedcorner/a-chart-face-pinched-at-a-vertex-by-four-coordinate-line-edges-is-untraced`
asks whether a chart face pinched so can be built: this one is, with two of its
edges curved).

Rows: `sweep::all what_a_tilted_cut_leaves_of_a_drum_finishes`.

## Closed (2026-12-28, `embedgate/sliver-between-shared-edges`)

The wall and the cut are signed from the arc on by the wall's bend off the cut
(`injective::bows_off`), so neither face has to be read at `V`. Of 70 cuts (14
places round the rim, the twelve above among them, at ψ 1e-1 to 1e-5) all
finish both sides, and each side asked again at three turns about a generic axis
is embedded. `f64`, default ε, on the gate's tip `964c5cc40d`.

Why `monotone_run` declines at one place and not another was not looked for:
no body here depends on it now.
