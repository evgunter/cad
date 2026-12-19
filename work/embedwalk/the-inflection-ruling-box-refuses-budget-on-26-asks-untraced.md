---
id: the-inflection-ruling-box-refuses-budget-on-26-asks-untraced
kind: issue
title: The box along an inflection ruling refuses Budget(Depth) on 26 gate asks once a lone curve's part is cut, untraced
status: closed
closed: 2026-12-16
opened: 2026-12-10
priority: P1
cost: M
---


## Finding

Measured by the probe pair of
`plane-faces-meeting-at-a-corner-across-crossing-carriers-are-not-parted-on-their-faces-beside-the-shared-cell`
(2026-12-10). The gate's ask was logged and passed
(`embedwalk/budget-remeasure-instrument`'s hook) on main `1d2cc6898b`
(probe run 48551287210) and with that row's fix, PR 8904 (run
48551296845).

`sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_an_inflection_ruling`
asks 454 solids, 350 of them `Embedded` on both. On main, 32 refuse
`Budget(Depth)`; with the fix, 26 do. All 26 are Plane/Plane except
`6v1`/`10v5`, which is Cylinder/Plane:

| pair | asks |
|---|---:|
| `2v1`/`14v1` | 4 |
| `5v1`/`10v5` | 4 |
| `6v1`/`10v5` | 4 |
| `9v3`/`10v3` | 4 |
| `11v7`/`12v3` | 2 |
| `2v1`/`16v1` | 2 |
| `2v1`/`9v5` | 2 |
| `5v1`/`8v5` | 2 |
| `5v3`/`12v3` | 2 |

The faces sit along a concave arc, so both flankers are tangent to the
box face and curve to opposite sides of it. No pair is traced: not its
cells, not what `parted_on_faces` read, and not whether it is the
line–arc vertex cell of
`work/embedcorner/a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path.md`
or another reading.

## Traced (2026-12-10)

Lane `embedwalk/junction-trace`. The harness is
`embedwalk/junction-trace-probe`, MEASUREMENT ONLY: main `2ec87308a4`
with `embedwalk/budget-remeasure-instrument`'s hook. For each ask that
refuses, it keeps:
- the distance-path pairs at depth 24 and the floor: both cells,
  each edge's kind, their `Local`, the part read;
- the near-path pairs at the floor, with the exit
  `injective::first_order` took, both presentations, the carrier arms'
  reads, tier 3's class and ties.

Hosted probe runs 48578821480, 48581642102 and 48584527325 (`sweep`,
default ε). The counts on all three: 350 `Embedded`, 26
`Budget(Depth)`, 30 `Uncertified Departure` at an edge, 40 at a
vertex, 8 `Uncertified SecondOrder` at an edge.

**The 26 `Budget` asks** are all distance-path pairs at the floor,
`Near` empty:

| cause | asks | routed to |
|---|---:|---|
| A plane cell holding a line, an arc and their vertex, read whole, beside a cell of the box's face `y = 1` (`2v1`/`14v1`, `2v1`/`9v5`, `2v1`/`16v1`, `5v1`/`10v5`, `9v3`/`10v3`, `11v7`/`12v3`, `5v3`/`12v3`, `5v1`/`8v5`) | 22 | `work/embedcorner/a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path.md` (evidence added, re-banded P1) |
| The concave wall's cell at the inflection ruling's vertex, read whole as a curved face, beside the plane `z = 0.5` (`6v1`/`10v5`) | 4 | `work/embedwalk/the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked.md` (evidence added, banded P1) |

The row is parked on those two. The `6v1`/`10v5` pair is Cylinder/Plane;
every other pair is Plane/Plane.

**The other 78 refusals** are on the near path, every one at the
ruling's vertices. They are not this row's, and each is routed:

| cause | asks | routed to |
|---|---:|---|
| A plane cell where a line and an arc leave a vertex tangent, unpresented: a horn at a vertex alone (32), a horn's sliver across its line (4), a straight corner at a vertex alone (8) | 44 | `work/embedcorner/a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path.md` (new, P1) |
| Plane/Cylinder across a `Seam` ruling | 20 | `work/embedsmooth/no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth.md` (evidence added) |
| An `End` ruling's end vertex, `second_order_edge` `Undecided` at every depth | 8 | `work/embedsmooth/at-a-wedge-0-rulings-end-vertex-the-second-order-arm-reads-undecided-at-every-depth.md` (new, P1) |
| A straight line→arc corner against the wall plane holding the line, both presented and unparted | 6 | `work/embedcorner/an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator.md` (new, P1) |

Not verified:
- what the 26 meet past the distance path, once parted there;
- why `5v1`'s one-line cell is read whole on `5v1`/`10v5` at rest;
- any eps row but the default.


## Measured (2026-12-10, a curved cell's part)

With a curved face's cell read as its face's part
(`injective::chart_part_rects`), the gate's asks read as before: 454,
350 embedded, 22 `Budget` (runs 48632057940 → 48632079143). Every
cell of the cylinder `6v1` the trace logged reads a part that covers
the cell: the ruling's vertex `25v1` sits at the cell's corner and the
face fills it (run 48638536048). The gap is the concave wall's sag,
not a part: `curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`.

## Measured on EMBED's corner-order-up (2026-12-12, EMBEDCORNER lane corner-unshared)

The fired trigger `a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path` is pruned: that row closed.

On EMBED's `embed/corner-order-up` (`42d8d1c18d`), with EMBEDWALK's gate log cherry-picked on (MEASUREMENT ONLY, locally, default ε), `a_box_along_an_inflection_ruling` refuses **no** `Budget`. Its 454 asks read:
- 370 Embedded;
- 20 Crosses, all Plane/Cylinder at `6v1`;
- 40 `Departure` at an edge;
- 24 `Departure` at a vertex.

The unit `a-plane-corner-is-read-whatever-the-pair-shares` stacked on it gives the same, ask for ask. Whether main still refuses Budget here is not measured.

## Re-measured on main (2026-12-16, lane `curved-remeasure`)

The 26 `Budget` asks are gone at the default ε. On main `3ca3f2c139`,
with the gate's ask logged and passed (hosted probe runs 49874311384,
49874426253 and 49874476301, slow set), the 454 asks read:
- at the default ε, which is 1e-9: 394 `Embedded`, 40 `Departure` at a
  vertex, 20 `Crosses` at the cylinder `6v1` (`d ≈ 5.7e-11`), and no
  `Budget`;
- at 1e-12: 394 `Embedded`, 44 `Departure`, 12 `Crosses`, and 4
  `Budget(Depth)` at Cylinder `6v1` / Plane `14v5` and `6v1` / `10v5`.
  These are the umbrella's "pair beside a shared vertex" class: 158
  splits at the shared vertex and 64 on the distance path, down to
  cells of `5e-7` to `1e-6` m (trace run 49893784802).

At 1e-6 the test times out at 1800 s after 255 asks, none refusing a
budget (run 49893740649). The `Crosses` are EMBEDCORNER's
`valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`.
The row stays parked on its umbrella, which carries the 1e-12 four.

## Closed (2026-12-16, lane `curved-traces`)

The four `Budget(Depth)` asks at `1e-12` are traced; see the umbrella's
closing section and the dated evidence on EMBEDCORNER's
`valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`
(run 49920515548).
- They are `6v1` against `14v5` and `10v5` beside the vertex `25v1`,
  shared alone. Each pair is on the distance path because one cell's
  ball clears the vertex at the band. Its boxes' separation stays under
  Kε to the floor.
- The same pairs read `Crosses` at `d ≈ 2.2e-13` in other asks.
- The fix is the crosses row's: EMBED's three-distances unit, PR 8408.
- The `Departure` at a vertex asks are EMBEDCORNER's parked
  `a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`.

No budget refusal is left untraced here, so the row closes.
