# EMBEDCHART — review: vertex-curves

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8138, branch `embedchart/vertex-curves`.
- **Frozen head**: `b3ff8436d06909f29293c952faedaad0d3106845` (main `7cc12396a` merged in, with 8073 and
  8097; if the branch moved, review the head you fetched and say so).
- **Implementer brief**: `briefs/vertex-curves.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/departure-reads-no-curved-corner-off-its-shared-edge.md`
  (its last two sections).
- **Measure branch**: `origin/embedchart/vertex-curves-measure`
  (`cb197af5d`; MEASUREMENT ONLY).
- **Probe branch**: `embedchart/vertex-curves-review-<your letter>`.

A pair sharing a vertex alone whose corner is two curves now reads in
three new ways, and 46 census asks moved `Refused → Embedded` (none
from `Crosses`):
- `vertex_corner_in` accepts a **half-disc** (an arc and its chord,
  two common ends); the far end is said to be refused by the quadrant's
  reach and the arc's leaving check.
- `present_quadrant` takes **the narrowest lean its cell reads**, 1/16
  then 1/4, for both quadrant presentations.
- New **`alone_run`**: two conic arcs leaving the vertex in decided
  opposite directions are read as one run through it, without
  `one_conic`. Its one new premise (`past_read`): a conic over less
  than a turn meets the vertex once.
- `curve_onward` moves the other arc to the vertex's lift; `stuck`
  types an alone run as stuck.

## Claims to falsify

1. **The half-disc's far end.** Build a half-disc whose chord's far end
   is inside the cell, near it, or where the arc re-enters past the
   chord; a chord shared elsewhere; an arc over more than half a turn.
   Does anything there certify that should not?
2. **The lean ladder.** A narrower lean narrows what the quadrant
   claims. Check each rung's argument is the one the old ¼ had, that
   the ladder never picks a lean the cell does not read decided, and
   that a mutant reading the wider rung where only the narrower holds
   goes red.
3. **`alone_run`'s premise.** "A conic over less than a turn meets the
   vertex once": find a stored arc that is a turn or more by its
   parameter, a periodic chart's copy, an arc whose lift puts a second
   copy of `V` in the cell. "Decided opposite directions": a pair whose
   directions are opposite within the band, a cusp (PR 8097's tied
   vertex must win there), a tangent pair (`SecondOrder`).
4. **`curve_onward`'s vertex check is defence** (the mutant dropping
   it went green). Confirm the lift makes it unreachable, or build the
   row that reaches it.
5. **No `Crosses` became `Embedded`,** on bodies the PR did not ask:
   build a pair at a vertex alone, two curves, that crosses near `V`.
6. **The 46 moves are true.** Sample the crossing-rods spins and
   `a_rim_across` bodies that moved; check they are embedded by an
   independent oracle.
7. **Couplings:** an alone corner's reading may now be a run, the
   quadrants are narrower, `curve_onward` runs on periodic charts at an
   alone corner, `stuck` takes `near`. Read every consumer.
8. **The §5 sweep** and its stated blind spot (a separator choosing its
   normal badly shows only in a trace).

## Siblings and main

- PR 8129 (`embedchart/both-shared`, in review) changes `corner_of`,
  `reading_in`, `graph_of` and `unsigned_against`; test-merge it and
  note conflicts.
- Main's reds, out of scope: `ruled_region…a_cones_circle_legs`
  (30 vs 29), and two pins main now reads `Embedded`/`Holds`
  (`a_cone_cut_out_through_its_base…`, the nodes row's ∪ leg), which
  a trace lane owns.
