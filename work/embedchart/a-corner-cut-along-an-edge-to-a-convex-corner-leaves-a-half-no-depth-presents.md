---
id: a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents
kind: issue
title: The walk's cut at a reflex chart corner runs along the corner's own edge, so the half beyond holds the edge's far vertex, a convex corner, on its side and is never presented: the revolved notch refuses at the depth floor at f64
status: open
opened: 2026-12-06
priority: P0
cost: M
---


## Finding

Measured 2026-12-06 for the EMBED program, from a body row on the
unmerged unit `embed/near-run` (`crates/topo/src/near_run_bodies/rows.rs`
at `c96eff0be2`, the row `the_controls_are_embedded_whole`).

**A valid body that main certified `Embedded` is refused on main.**
`the_revolved_notch(clear(), [0.0; 3])` at `ε = 1e-9`, `f64`:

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

Before PR 8072, `Size::fixture` does not exist: there the circle's
radius is a bare `T`.
