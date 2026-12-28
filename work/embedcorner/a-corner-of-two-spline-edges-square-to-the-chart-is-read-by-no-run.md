---
id: a-corner-of-two-spline-edges-square-to-the-chart-is-read-by-no-run
kind: issue
title: A corner where two spline edges meet square to a face's chart axes is read at no depth, so a plate with a lofted boss or pocket cannot be drafted and a cut loft is refused at rest
status: closed
opened: 2026-12-24
priority: P0
cost: M
refs: [a-planar-corner-of-two-straight-nets-is-presented-at-no-depth, a-boolean-plane-cut-along-a-walls-level-row-is-marched-and-its-image-misses]
branch: embedcorner/spline-corner
closed: 2026-12-28
pr: 11539
---

## Finding

From the rest ask's hunt (2026-12-24), on main `f268050575`, f64, ε 1e-9.

**A door asks it today.** `topo::draft_faces` asks each plane face that a
draft changes against each curved face near it. A plate with a lofted boss or
pocket, one outer side drafted by 2 degrees, refuses at `f64`:

    InterferenceUncertified { wall: 2v1, other: 7v5,
      refusal: Uncertified { shared: Edge(29v1), arm: Departure } }

`2v1` is the plate's top and `7v5` a wall of the loft. No drafted wall touches
the loft, and the draft's page serves a curved face that no drafted wall
meets.

**The bodies**, 20 mm (`z` = 0.02 m). `P` is the loft, degree 2, of the square
`±0.5z` at height 0, the trapezoid flared to `0.6875z` at `0.5z`, and the
square again at `z`. Each has straight sides, so each wall is a spline face
with straight level rows.

| body | verdict | pair, at |
|---|---|---|
| the plate `±z`, `0.6z` to `0.8z`, less `P`, its `+x` side drafted | the draft refuses | plate top, wall, Edge 29v1 at 20v1 |
| the same plate with `P` united | the draft refuses | the same |
| the same two, undrafted, asked whole | `Uncertified`, `Departure`, 10 s | plate `1v1`, wall, at a corner of the hole |
| `P` cut level at `0.6z` | the same, 4 s | wall `4v1`, cap `12v3`, Edge 20v3 at 14v1 |
| `P` cut at `0.6z` by a plane leaning 0.3 rad | the same | wall, cap, at a corner of the cap |
| `P` less the box `x > 0.2z, y > 0.1z, z > 0.4z` | the same, 2 s | wall `4v1`, the box's floor `9v3`, Edge 28v1 at 16v1 |

**What is not read.** A plane cuts such a wall in a straight line, and the
boolean stores it as a cubic spline (`Curve3::Nurbs`), not a line. The face
with the corner is `Local` in every cell that holds the vertex, down to the
depth floor, while its partner is presented. On the plate and the caps that
face is the plane. On the bitten loft it is the wall itself, at the bite's
reflex corner.

Traced in `graph_read` (`crates/topo/src/injective.rs`):

- over the axis that the shared edge does not advance on, it is no graph;
- over the other axis, a spline edge has no form past its end
  (`Through::stops`), so with a curved next edge it is read only as one run
  with that edge (`curve_onward`). The next edge leaves square to the first
  and does not advance along the axis, so there is no run.

The angle is decided (`leaves_curve` answers `Face` on the caps and `Reflex` on
the plate), and nothing reads it. A straight next edge has the fold-back
there (`stays_behind`), but a straight spline is not taken as a line.

**Turned off the axes it is read.** With `P` turned about its own axis by 0.2, 0.5
or 0.78 rad, the draft of the plate less `P` builds, and the level cut's cap is
no longer the first to refuse: both edges then advance along one axis, and the run
reads the corner. A loft in line with its plate is the usual one. Both turned
bodies, and the plate with `P` united, are `Embedded` at rest since PR 10808,
which closed
`embedsmooth/a-spline-walls-side-an-ulp-past-its-seams-end-is-read-under-no-graph`.

**Traced before, on a spline face**:
`embedsmooth/a-corner-of-two-spline-rows-at-a-trim-crossing-is-read-but-presented-at-no-depth`
(closed) found this same exit on the C-prism and lists four ways to mend it. It
was closed by having the importer state those edges as the wall's isos, which
gives a plane face nothing, and a boolean's cut makes no such statement.

The straight vertex between two halves of one straight spline is another
corner with the same edges:
`embedgate/a-planar-corner-of-two-straight-nets-is-presented-at-no-depth`.

## Measured again, and the corner read (2026-12-26, `embedcorner/spline-corner`)

On main `c10d6c7bd07` (after `192ae4d98a`, a spline wall's corner at a
vertex alone read as its quadrant), at `f64`, ε 1e-9, the bodies built as
above (`sweep::all a_square_cornered_loft_is_read_at_its_corners`):

| body | on main | with the fold-back |
|---|---|---|
| plate less `P`, its `+x` side drafted | the draft builds | builds |
| plate with `P`, the same | the draft builds | builds |
| both, asked whole, five poses | `Embedded` | `Embedded` |
| `P` cut level, below and above, five poses | `Embedded` | `Embedded` |
| `P` cut leaning 0.3 rad, the same | `Embedded` | `Embedded` |
| `P` bitten, five poses | `Departure` across a wall edge | the same, but turned: another wall pair |

So five of the six bodies were `Embedded` already on that main, and the
corner this row names was still read by no run: those pairs were certified
another way (not traced to the arm; the plane's carrier signing the wall's
presentation, `signing_carrier`, is the likely one), and no verdict waited on
it. At `Interval` every boolean refuses at its own door
before the gate (`GermSectionUnbuilt` with `NoMarch`; the bite
`CurvedPierceUnsupported`).

The lane reads the corner: a curve with no form past its vertex now folds
back past a curved next edge, as past a straight one, where the run is not
read (`graph_read`'s fold-back past a curved `O`, `leaves_curve_as`). Traced,
it presents the level and leaning caps' corners and the loft walls' convex
corners. The bite's refusal is the wall's reflex corner, filed on
`embedsmooth/a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading`.

## Closed (2026-12-28)

PR 11539 merged as `8460d1c22c6`: `graph_read` folds a stopped curve back past a curved next edge, so the spline
corner square to the chart is read. The square loft bitten at a corner still refuses `Departure` across four pairs
(each where a box face leaves a loft wall); that is EMBEDSMOOTH's
`a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading`, where the PR wrote the four pairs down.
