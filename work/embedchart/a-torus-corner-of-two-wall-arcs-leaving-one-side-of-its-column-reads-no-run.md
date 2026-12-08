---
id: a-torus-corner-of-two-wall-arcs-leaving-one-side-of-its-column-reads-no-run
kind: issue
title: A torus corner of two wall arcs that both leave the vertex on one side of its v column (a wedge) is no graph over v, and no reading takes it as a run over u: the fat corner bar's two-wall corners stay unread
status: closed
closed: 2026-12-05
pr: 8302
opened: 2026-12-02
priority: P1
cost: M
---


## Finding

Found by `embedchart/torus-wall-corner`. Two transverse wall images
through a vertex `V` of a torus face cut a small disc about `V` into
four sectors. Each wall image is a graph over `v` (`v = v0 + σ·t`).
The two side sectors are bounded by one arc that comes to `V` from
below `V`'s column and one that leaves it above. `present_walls`
reads those as one run over `v` (`Reading::Walls`). The top and
bottom sectors are bounded by two arcs on the same side of the
column, a wedge. That is no graph over `v` at any depth:
`present_walls` returns `Structural` where `E` arrives and `O` leaves
with opposite signs of `dv`. Near `V` such a wedge is a graph over `u`,
one arc each side of `V`'s `u`, wherever both arcs are monotone in `u`
there. A wall image's `u = u0 + κ·atan2(f(t), d)` is monotone except
at the oval's azimuth extremes (`t = 0, π`).

**Every two-wall corner of the fat corner bar is a wedge.** On the
measure branch (`embedchart/torus-wall-corner-measure`, `TMP_GATE` +
the presentation probe `TMP_CVP`/`TMP_CVS` + `TMP_TWC`),
`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`
prints only `walls-cusp` from `present_walls`, about 91,700 times.
In every print the two arcs have opposite `σ` and the loop reads
them consistently (`plus` equal), so both leave `V` on one side of
its column. 184 of the bar's 240 refused asks end on the torus at
this return (`budget/d40-44 split:unpresented Torus:Structural`
against the probe-presented plane).

**What would read it.** The run over `u`: each arc's parameters over
the `u` columns, which is not linear in `t`, so they come from pieces
decided monotone (`monotone_run`, `narrowed`), as `graph_read` reads a
harmonic curve. The other edge is curved, so the run's onward step
is not `line_onward`. It is a curve run on from the vertex. That is
EMBEDCORNER's `curve_onward` (`embedcorner/curve-corner`, PR 8028, a
plane corner of two curves as one run). Taking that onto the torus
for a wall image is the natural home, once 8028 lands.

**Not owed a refusal.** The wedge is a genuine corner of the face
(the bar's end plane against its side plane, both spirics), so it is
owed a reading, not a named refusal.

## 2026-12-03: with PR 8028 merged, a wedge never reaches `curve_onward`

`embedchart/torus-wall-corner`'s fix pass merged main with PR 8028's
`curve_onward` in. `reading` (`injective.rs`, its `if curved(e)` arm)
returns `Reading::Walls` for every corner whose shared edge and other
edge are both wall images, before the `onward` closure that would give
`Reading::Curve` is asked. `present_walls` then types the wedge
`Structural` at the vertex (`Stuck::at(c.vertex)`, its step-1 advance
check), so the corner is never offered to `curve_onward`. Two things
stand between a wedge and `curve_onward` today, not one: that dispatch
order, and `onward`'s own scope (`periodic_axes(s) == [false; 2]`),
which a torus never meets. Left as it is in that pass; reading the
wedge as a run over `u` changes both.

## Closed

`embedchart/torus-wedge`. `reading` gives a wedge of two wall images
`Reading::Wedge` (the one test, `wedge`, that `present_walls` asks too)
where both read as curves and the other spans less than a turn
(`walls_run`). It is presented by the shared wall as a curve
(`present_curved`): over `u`, the wall up to `V` and the other wall on
from it as one run (`curve_onward`, its periodic scope widened to two
wall images, whose reach on either axis is under a turn), or the wall
alone where the other is decided onto its face side. Where either arc's
piece at `V` is not decided to advance along `u` (near `t = 0, π`) the
corner stays `Structural` (`wedge_advances`).

On the fat corner bar 160 of the 184 asks that refused at the wedge now
hold (25 → 185 `Embedded` of 265); the other 24 present the run and
refuse at `graph_run`, filed on
`a-run-turning-square-at-its-vertex-is-signed-by-no-separator`. The lens
body row holds in all ten runs, re-pinned there. The pierced ring is
unchanged (`the-torus-wall-corner-body-rows-refuse-at-an-untraced-exit-since-the-plane-reads-its-spiric`).
The bar's other 56 refusals did not move: 32 at a two-wall corner at a
vertex the pair shares alone
(`a-torus-corner-of-two-wall-images-at-a-vertex-alone-reads-no-run`),
12 at two shared wall images
(`a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run`),
and 12 torus × torus pairs at depth 10, both faces unplaced on a shared
coordinate line
(`work/embedwalk/a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced.md`).

