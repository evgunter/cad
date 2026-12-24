---
id: the-at-rest-ask-takes-seconds-on-two-cone-wedges-and-a-thin-torus
kind: issue
title: The at-rest ask takes seconds on nine valid bodies of a few curved faces
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

`topo::clearance::embedded_at_rest` spends about a second or more on each of nine
valid bodies of a few curved faces. The times are of one ask, in the test
build at optimisation level 1, on a session container (one of its seconds
was 1.19 of a CI runner's), on `embedgate/gate` with merge 3 in. Main
builds each in under 0.05 s, where nothing asks.

**The full cone wedge.** The triangle `(0,0) (1,0) (0,1)` revolved about
`y` by `2π − x`, whose two caps close on each other as `x` falls:

| `x` | 0.3 | 0.1 | 0.05 | 0.04 | 0.03 | 0.02 | 0.012 | 0.01 | 0.009 |
|---|---|---|---|---|---|---|---|---|---|
| s | 0.04 | 0.13 | 0.22 | 0.37 | 1.97 | 1.97 | 7.2 | 13.2 | 13.0 |

At `x = 0.01` nearly all of it is the cell walk of the two cap-against-wall
pairs (plane × cone, 7.1 s and 6.2 s). Other sizes read alike there: height
0.9 is 11.8 s, base 0.9 is 13.7 s, height 1.1 is 13.6 s.

**The slender cone wedge.** The triangle `(0,0) (s,0) (0,1)` revolved by
`θ`, at `s = 0.001`:

| `θ` | π/3 | π/2 − 10⁻³ | π/2 − 10⁻⁶ | π/2 | π/2 + 10⁻² | π/2 + 0.1 | 2 | π |
|---|---|---|---|---|---|---|---|---|
| s | 0.009 | 0.010 | 2.56 | 2.53 | 2.49 | 2.09 | 0.022 | 0.018 |

All of it is one plane × cone pair. At a quarter turn it grows as the base
shrinks: 0.29 s at `s = 0.01`, 0.55 at 0.005, 0.90 at 0.003, 1.32 at 0.002.

**The thin torus.** A whole revolve of a circle of radius `r` at `R` from
the axis: 1.63 s at `(R, r) = (10, 0.05)`, and it falls with `R/r`: 0.86 at
`(10, 0.1)`, 0.45 at `(10, 0.2)`, 0.26 at `(10, 0.4)`, 0.87 at `(5, 0.05)`,
0.25 at `(1, 0.05)`, 0.07 at `(2, 0.5)`.

**Six more**, on `embedgate/gate` `50f58971d5`, each one ask in the same
seconds, with the pairs that hold the most of it. All of it is the cell
walk but for a few hundredths.

| body | ask | the pairs |
|---|---|---|
| the klein elbow: a disc of radius 0.275 a quarter turn about an axis 1.2 off, hollowed by 0.02 | 1.61 | plane × torus, each end cap against each wall: up to 0.30 a pair |
| the sectioned vessel: a torus-walled profile a quarter turn, hollowed by 1/128 | 0.87 | plane × torus: two of 0.15, the rest smaller |
| the thin lemon wedge: `(0,−1)` to `(0,1)` at bulge 0.002, turned `π + 0.5` | 2.41 | its two caps against each other, plane × plane: 2.16. At bulge 0.02 the ask is 0.34 and that pair 0.27 |
| two cylinders of one radius (1, half-length 1.2) crossing square, united | 1.16, 0.94 | cylinder × cylinder, many: no pair over 0.11. The two times are its two poses |
| the thin torus (1, 0.05) less the box `x > 0.8, y > 0` | 1.39 | torus × torus 0.52, torus × plane 0.26 and 0.13. The whole torus is 0.25 |
| the lantern `(0.2,0) (0.6,0) (0.6,0.3) (1,0.3) (0.8,0.9) (0.35,1.2) (0.2,1.2)` in a full turn, its rim at `(1,0.3)` filleted at 0.04 | 0.88 | torus × plane 0.45, torus × cone 0.41. With `(1,0.6) (0.8,0.6)` for the fourth and fifth points, 0.36, of it torus × plane 0.34 |

## Where it shows

- `crates/mesh/tests/review_m2_pr6_walk_shapes.rs`,
  `survives_near_full_wedge_pole_junction_unwrap`, turned its cone to
  `2π − 0.01`. It turns it to `2π − 0.05` now, on the flat side of the
  step.
- `crates/mesh/tests/revolves.rs`,
  `apex_wedges_never_size_to_a_single_azimuth_column`, revolved the slender
  cone by `π/2`. It revolves it by `π/2 − 10⁻³` now.
- `crates/mesh/tests/review_m2_pr6_errors.rs`,
  `survives_certificate_exceeded_unreachable_over_body_sweep`, and
  `crates/mesh/src/trimmed.rs`,
  `a_tube_thinner_than_its_sag_meshes_on_the_chart_lane`, still build the
  `(10, 0.05)` torus: its triangle counts are pinned.

- The six more, each still built by the test named:
  - the elbow and the vessel: `crates/mesh/src/trimmed.rs`,
    `a_cone_faces_window_reads_its_widest_edge`;
  - the lemon wedge: `crates/mesh/tests/a_thin_lemons_poles_are_its_rows.rs`,
    `a_thin_lemon_meshes_at_its_poles`;
  - the crossing cylinders: `crates/editor-core/tests/seat7_sweep_lowering.rs`,
    `one_declared_radius_decides_equal_radii_at_the_germ_as_its_kernel_twin_does`;
  - the cut torus: `crates/mesh/src/division.rs`,
    `an_end_line_is_its_polygon_corner_bitwise_on_its_own_face`;
  - the filleted mouth: `crates/editor-core/tests/blend5_r1_probes.rs`,
    `the_host_role_moves_when_a_parameter_edit_makes_a_support_planar`.

So no test holds the two cone costs: whoever takes this row builds the two
wedges above and reads their times.

## Done when

Each of the nine bodies' asks takes a time of the order of its
neighbours' (the cone at `2π − 0.05`, the slender cone at `π/3`, the torus
of `(2, 0.5)`, the lemon wedge at bulge 0.02) or of a few tenths of a
second where it has none, or this row says which of them has no cheaper proof, and
why.
