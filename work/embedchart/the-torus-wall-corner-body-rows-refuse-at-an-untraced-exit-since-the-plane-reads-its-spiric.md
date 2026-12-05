---
id: the-torus-wall-corner-body-rows-refuse-at-an-untraced-exit-since-the-plane-reads-its-spiric
kind: issue
title: The torus-wall-corner body rows still refuse Departure on a plane cap against its torus after the plane reads its spiric (PR 8050), at an exit no one has traced, and the lens now takes 74 s at opt-level 1
status: open
opened: 2026-12-03
priority: P2
cost: M
---



## Finding

Found by `embedchart/torus-wall-corner` when it merged main after PRs
8046 and 8050. The body suite
`crates/sweep/tests/a_torus_wall_corner_waits_on_the_planes_side.rs`
was written to pin the plane's exit: before 8050 a plane face bounded by
a spiric had no chart image of it
(`curved-presentation-reads-plane-and-cylinder-images-only`, now
closed). 8050 reads a spiric's image on its cutting plane by its
enclosures alone (`Form::Row` in `injective.rs`, `Form::of`).

Measured on the branch after that merge (`bec8c1eb6f`, `sweep --test
all`, dev opt-level 1), both rows still pass: `Departure` in all ten
runs each, the refused pair holding a plane.

- **The pierced ring**: plane × torus in every run, as before; 66 s
  (was about 46 s on the same box).
- **The lens**: the first refused pair moved from plane × plane (the
  end square against its side) to **torus × plane** in every run; 74 s
  alone (was 2 to 3 s).

On the PR gate's runner (head `0b3a9a999e`, the `ci` profile's slow
set) the two run 73 s (the pierced ring) and 84 s (the lens), against
7.2 s and 1.0 s there before the merge.

So the plane side is now read and the refusal comes from somewhere not
traced: the torus's wedge two-wall corners
(`a-torus-corner-of-two-wall-arcs-leaving-one-side-of-its-column-reads-no-run`),
the square run
(`a-run-turning-square-at-its-vertex-is-signed-by-no-separator`), or a
`Form::Row` side that no separator signs. The suite's name and pins
("waits on the plane's side") describe the old exit.

**Owed**: trace each body's refusing pair to its site, re-pin the rows
at that named exit (and rename the suite), and decide whether the
lens's 74 s is the depth walk of an unsigned `Form::Row` side or
expected cost.

## 2026-12-05: the lens holds; the pierced ring's exit is the torus side

`embedchart/torus-wedge` reads the lens's torus corners (wedges of two
wall images) over `u` as one run. Measured on
`embedchart/torus-wedge-measure` (census door `TMP_GATE`, dev opt-level
1), before and after the fix:

- **The lens** refused `Departure` in all ten runs, torus × plane, the
  torus `Structural` at `present_walls`' wedge return. It is now
  `Embedded` in all ten, about 2 s each. Its row is re-pinned there
  (`the_lens_holds_in_every_pose`).
- **The pierced ring** is unchanged: `Departure`, plane × torus, in all
  ten runs. The refusing pair reaches the depth floor (`Depth { 40 }`)
  with the plane presented and the torus side `Local`; no reading of a
  wedge is reached (it has none). Which arm leaves the torus `Local`
  there is not traced.

The suite is renamed there too, to
`crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs`.
Still owed here: the pierced ring's torus exit.

