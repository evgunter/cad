---
id: a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents
kind: issue
title: The walk's cut at a reflex chart corner runs along the corner's own edge, so the half beyond holds the edge's far vertex, a convex corner, on its side and is never presented: the revolved notch refuses at the depth floor at f64
status: closed
closed: 2026-12-06
pr: 8554
opened: 2026-12-06
priority: P0
cost: M
---


## Finding

Measured 2026-12-06 for the EMBED program, from a body row on the
unmerged unit `embed/near-run` (`crates/topo/src/near_run_bodies/rows.rs`
at `c96eff0be2`, the row `the_controls_are_embedded_whole`).

**A valid body that main certified `Embedded` is refused on main.**
`the_revolved_notch(clear(), [0.0; 3])` at `ε = 1e-9`, `f64`, on main
to `14a2725533`; on `e0acee482` the same refusal is
`the_revolved_notch(clear(), [100.0, -100.0, 100.0])` (a hundred units
out) alone, and the body as built is `Embedded`:

    Refused(Uncertified { a: FaceKey(1v1), b: FaceKey(2v1),
                          shared: Edge(EdgeKey(3v1)), arm: Departure })

**P0** because the refusal is the embedding question's: a valid body is
refused by the gate a normal verb runs on what it builds (`validate`,
the solid's `Embedded` read). Nothing is wrong with the body.

### The body

The notch polyhedron (`NOTCH_CORNERS`, `NOTCH_FACES` in that file),
revolved: local `(x, y, z)` goes to radius `1 + y` and angle `−0.6·x`
about the `z` axis. With `t = 5e-5 / √(1 − 25e-10)` (the slope) and
`a = clear() = 5·band / 5e-5` (the narrow arm's width):

- `S` (face `2v1`): a cone whose apex is at `z = −t` on the axis and
  whose half-angle is `atan(1/t)`, nearly flat. Its loop is
  `P0 P1 B2 B1 N1 N0 A1 A0`. For `θ ∈ [−1.2, −0.9]` and `[−0.3, 0]` it
  runs out to `r = 2`; for `θ ∈ [−0.9, −0.3]` it runs only to `r = 1 + a`
  (the notch). `N1` (θ −0.9, r 1 + a) and `N0` (θ −0.3) are its reflex
  chart corners; `B1` (θ −0.9, r 2) and `A1` are convex.
- `T`: the 45° cone from `S`'s narrow rim `N0–N1` up to the back wall.
  `S` and `T` share the arc `N1–N0`.
- `back` (face `1v1`): the cylinder `r = 2`, `z` from `0` up to `t`,
  and up to the wall's height over `θ ∈ [−0.9, −0.3]`.
- `P`: the plane `z = 0`. `end0`, `end2`, `stepL`, `stepR`: half-planes
  through the axis.
- Edge `3v1` is `B2–B1`: the arc `r = 2, z = t, θ ∈ [−1.2, −0.9]`, which
  `S` and `back` share. Along it `S` (normal within `5e-5` of vertical)
  meets `back` (normal horizontal) at a transversal convex crease of
  about 90°. Tier 3 reads it `Crease(Convex)`.

Every edge is set as its two carriers' intersection, with a witness
(`EdgeDescriptionSpec::Intersection`), and `pcurves` are minted. Main
certified this body `Embedded` at `a60dc87b17` and at every commit
tested through `9cbe854b16`.

```rust
let to3 = |[x, y, z]: P| { let (r, th) = (1.0 + y, -0.6 * x); [r * th.cos(), r * th.sin(), z] };
// S: Cone { frame: ([0, 0, -t], z, x), half_angle: atan(1 / t) }, sense false
// T: Cone { frame: ([0, 0, a*t - 1 - a], z, x), half_angle: π/4 }, sense false
// back: Cylinder { frame: ([0; 3], z, x), radius: 2 }, sense true
// P: Plane z = 0 facing −z; walls: planes through the axis at θ = 0, −0.3, −0.9, −1.2
```

### First bad merge

`2fa6bcd4ef`, the merge of PR 8309 (`embedchart/grid-on-line`).

- Its first parent's `crates/` are `9cbe854b16`'s: **PASS**, 0.323 s.
- `2fa6bcd4ef`: **FAIL**, 0.255 s, with the payload above.
- The rest of the bisection of the 120 first-parent merges from
  `a60dc87b17` to `2247d94daf` that touch topo, geom-brep, geom,
  geom-core or sweep (PASS unless marked): `128db74224` (PR 7974,
  stuck typing, 0.264 s), `770c173269`, `5a102224a9`, `81bc13f281`,
  `9cbe854b16`; `9fc42bd473` FAIL.
- Current `origin/main` `14a2725533`: FAIL, 0.310 s.

All timings are of the one test alone, gate profile (opt-level 1,
line-tables-only, debuginfo stripped, LTO off, `CARGO_INCREMENTAL=0`).

### Raising site

The refusal does not come from `injective::departure`. None of the
three `Uncertified { arm: Departure }` returns in `first_order` fires.
It is `clearance`'s depth floor: a `Split { arm: Departure, shared:
Edge(3v1) }` turned into `Uncertified` when `split_by` meets
`CellBudget::Depth { max_cell_depth: 40 }`. The walk reaches it in
0.3 s because one cell pair splits about 31 times in a single chain
(4 to 6 outcomes per depth from 9 to 40) without shrinking toward
anything it can read.

The last pair (`S`'s chart is the whole turn, so θ −0.9 is u 5.38318…):

    STOP Depth{40} d=40
      back a = u [-0.9, -0.89883], v [0, 0.00195]
      S    b = u [5.383185307179585, 5.38436], v [1.99805, 2.0000000025]
    first_order: px = Of, py = Err(Local), classes [(3v1, Crease(Convex))],
                 near { edges: [(0, 2)], vertices: [B1] }, neither stuck
    exit: `let (Ok(px), Ok(py)) = … else { return Split { Departure } }`

Every link of the chain exits the same way: `S` is `Unpresented::Local`.

### Cause

Within PR 8309 the cause is `clearance::cut_at`, through
`injective::corner_cut`. The PR's other change, the whole-turn window
from the widest gap (`cover::turn_window`, `clearance`'s
`turn_from`), plays no part.

- `corner_cut` cuts `S`'s whole-turn cell on `u` at its reflex corner
  `N1`'s line, θ = −0.9. That line is `N1`'s own ruling edge
  `B1–N1` (`S` ∩ `stepR`). The edge runs to `B1`, a **convex** corner
  of `S`, which the cell also holds: it sits 2.5e-9 under the cell's
  top, the window's slack past `r = 2`.
- The half on the high-`u` side holds none of `S` near `B1`: past
  θ = −0.9, `S` stops at `r = 1 + a`. What it does hold is the edge
  `B1–N1` along its low side, with `B1` and the end of `B2–B1` at its
  corner.
- The presentation reads that cell `Local`: more boundary than it
  reads.
- Every later halving keeps `B1` at the cell's corner on the same line,
  so the configuration is the same at every depth. It stays paired with
  `back`'s cell beside `B1`, which shares `B1` and has edge `3v1`
  near. So the pair splits to the floor.
- `cut_at`'s doc premise is that "the cell's two halves each hold it on
  their common side, where the open-side reading presents them". That
  premise holds for the reflex corner. It does not hold for the far
  vertex of the corner's edge, which lies on the same cut.
- Before the merge, `S`'s cells were halved from `[0, 2π]` and never had
  a side on θ = −0.9.

### The probes that separate the causes

All on `2fa6bcd4ef`, on one build:

- `cut_at` returning the midpoint always, with `turn_window` kept:
  **PASS**, 0.338 s. So `turn_window` is not the cause.
- `cut_at` skipping the cut for `S` only (`2v1`): **PASS**, 0.477 s.
  So `S`'s cut is the cause.
- `cut_at` skipping the cut for `back` only (`1v1`): **FAIL**, the same
  depth-40 stop. Halving `back`'s `[−1.2, 0]` reaches −0.9 anyway, so
  `back`'s cut is not the cause.

### How wide

From the raising site: a face with a reflex chart corner (two
coordinate-line edges), where the edge along the cut axis runs to
another vertex the cell holds strictly inside, and a partner face meets
that vertex. The half beyond the cut then holds the vertex on its side
with the face absent past it, and no depth presents it.

Not settled:

- The planar notch, the same topology with every face a plane, holds on
  main (the row's first asserts). So not every such corner trips this.
- The difference may be the curved chart's window slack, which puts
  `B1` strictly inside the cell rather than on its bound. That is not
  measured.
- `crates/sweep/tests/self_intersection_proves_injectivity.rs` was not
  run. The last nightly read, `98189aee34`, predates PR 8309. The
  nightly running at `2f4cb3e17c` includes it.

### Reproduction

1. Copy `crates/topo/src/near_run_bodies/` from `c96eff0be2` onto main.
2. Append `#[cfg(test)] mod near_run_bodies;` to
   `crates/topo/src/lib.rs`.
3. Run `cargo nextest run -p topo -E
   'test(/near_run_bodies::at_f64::rows::the_controls_are_embedded_whole/)'`.

On `e0acee482` that row fails on its "a hundred units out" read, its
as-built read passing. The witness is that one pose at `f64` alone (at
`Interval`, and in the other poses, the edge's end and the extent agree
within `few_ulps`), so a change of rounding anywhere in the lift loses
it without a sign. `revolved_notch_bodies` (PR 8554) asks every pose at
both scalars.

Before PR 8072, `Size::fixture` does not exist: there the circle's
radius is a bare `T`.

### More witnesses (EMBEDCORNER's `embedcorner/brick-steep-end`, 2026-12-06)

**The brick, at a vertex alone: read on EMBEDCORNER's side.**
`sweep::all band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose`
turned red at PR 8309 (bisected; it passes with `split_by` taking the
midpoint). It is this row's mechanism:
- `corner_cut` cuts the fillet cylinder's cell at the reflex corner
  `17v1`'s line `v = −0.85`;
- that line is the edge `24v1` along its whole length;
- the edge's far end `18v1`, a convex corner of the line and a curve
  that face `10v1` shares with the plane `12v1` alone, lands on the
  cells' common side.

The cells below the line meet the corner's quadrant only along its
axis, and `quadrant` refused a range of no width there. EMBEDCORNER's
fix mirrors `R` across the line there (`past_line`). The full trace is in
`work/embedcorner/main-red-the-brick-through-a-steep-elliptic-end-refuses-at-a-vertex-at-f64.md`.
It does not read this row's notch: that is a shared edge with two
lines at the far corner, not `quadrant`'s line–curve or curve–curve
corner at a vertex alone.

**Two census bodies the cut refuses at a shared edge, unread.** These
come from EMBED's census door (`TMP_GATE` at `validate`, the 90 census
tests, dev opt-level 1). Main `f6f1dd25ae` was compared with the same
tree with `split_by` taking the midpoint:
- `a_ruling_through_a_box_corner_edge::a_wall_through_a_box_edge_builds_every_op_but_the_ring`:
  2 asks `Embedded → Refused(Uncertified { shared: Edge, arm: Departure })`;
- `parallel_cylinder_join::a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew`:
  6 asks, the same;
- the cut's gain, by the same comparison:
  `parallel_cylinder_join::a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings`,
  8 asks `Refused → Embedded`.

The census's `Crosses` is byte-identical both ways. EMBEDCORNER's fix
moves none of these: the census is byte-identical with and without it.

Traced at the depth floor on the box-corner test:
- the cylinder face's cell is `u ∈ (−0.00307, 6.99e-15)`,
  `v ∈ (2.998, 3.0)`, at the chart corner `7v1` of the lines `u = 0`
  (`7v1`'s edge) and `v = 3` (`15v1`);
- the line `u = 0` lies `7e-15` inside the cell, and `v = 3` is its
  side;
- the face is `Local` from `graph` (`graph_read` reads no graph), and
  the plane partner presents.

That is the shape of
`a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner`,
reached here by the cut. Not checked: whether the side at `6.99e-15`
is the cut's, at the line moved by whole turns to the cell's middle
(`corner_cut`'s `wrap`), which is not the stored value. `corner_cut`'s
doc says such a cut "only costs the cell its halving".

### Trace (`embedchart/corner-cut-far-vertex`, 2026-12-06)

On `origin/main` `e0acee482`, the revolved notch a hundred units out at
`f64`, `S`'s cells past the cut at θ = −0.9 (`u = 5.383185307179583`),
every depth from 9 to 40:

- `present_chart_in` reads `S`'s sheet `Within(1.00000000125,
  2.0000000025000007)` on `v`, so the rectangle stops at the extent's
  top, not the window's (the 2.5e-9 slack is clipped off since PR 8424).
- The ruling `B1–N1` (`u` line, face below in `u`) is `outside`, at
  the cell's low side by the touch. Its `v` range ends at
  `2.0000000024999958`: **4.9e-15 under the rectangle's top**, more
  than `few_ulps(2) = 3.6e-15`. That end and the extent's are two
  enclosures of `B1`.
- The arc `B2–B1` (`v = 2.0000000025`, face below) is `beside`: its
  edge meets the cell's `u` span only at `B1`, so the cell is on no
  line's face side.
- `vacuous` asks the ruling to cover the rectangle's side by its own
  range. It falls 4.9e-15 short at `B1`, so the cell is `Local`, at
  every depth, beside `back`'s cell at `B1`.

**The fix is (b)**: `vacuous` runs the touching line's edges on past
the corner they end at, by its key, to the other line's far bound
(`run_on`, the run-on `sides_are_the_faces` already reads), so the
cell is `Vacuous`. The cut
stays. It is where the defect starts: a cell past a convex corner whose
side edge ends a rounding short of the other line holds none of the
face however the walk reached it.

**Why the planar notch holds, and the revolved notch as built**: there
the edge's end and the extent agree within `few_ulps`, so the edge
covers the side unaided. A hundred units out the cone's lift rounds
them 4.9e-15 apart. The slack hypothesis above is not it.

**The census bodies** (box corner, the rod over a long wall) are
`Embedded` on `e0acee482` before this fix, over every ask through the
door. A merge between `f6f1dd25ae` and it moved them (PR 8424's clipped
rectangle is the likely one; not bisected).

## Closed (2026-12-06, PR 8554)

`vacuous` now runs a touching edge's range on past the corner at its end, to the partner line's far bound, through `run_on`. The guard is run_on's direction (toward the partner's non-face side); no convexity is read. The stretch rests on the joint concession: two readings of one vertex, read by its key, as in `sides_are_the_faces`. The cut (`cut_at`/`corner_cut`) is unchanged, and its gain is kept. The revolved notch is ported as `revolved_notch_bodies` and is Embedded in five poses at both scalars at ε 1e-6. Its refusals at smaller ε, which are not the cut's, are filed on EMBED's slate. The tour walk is byte-identical (82/85). Dual review.
