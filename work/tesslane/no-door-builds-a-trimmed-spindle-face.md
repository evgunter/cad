---
id: no-door-builds-a-trimmed-spindle-face
kind: issue
title: No door builds a trimmed spindle face: the trimmed lane's spindle row is unreached
status: open
opened: 2026-11-14
priority: P3
cost: M
---


## Finding

The trimmed lane has a spindle row (`crates/mesh/src/chart_table.rs:97`,
its lattice steps at `:308`, its certificate at `:364`), and
`crate::tessellate::lane_of` routes a spindle face there when its outer
loop carries a non-iso carrier. No door builds such a face, so no body
in the suite meshes on that row:

- A revolve of a profile meeting its axis at two vertices (the lemon,
  a bulge loop from `(0, −√0.75)` to `(0, √0.75)`) builds one spindle
  face bounded by its wrap meridian alone, and it meshes on the curved
  lane.
- Splitting the lemon by a tilted, an axial or a level plane refuses
  `SplitReduceError::CurvedBooleanUnsupported { kind: Spindle }`
  (`crates/topo/src/splitting/neighborhood.rs:54`, `:114`).
- All six booleans of the lemon with a brick refuse
  `BooleanError::CurvedPairUnsupported { site: OperandGate, kind: Spindle }`
  (`crates/topo/src/boolean/reduce.rs:625`).

Measured on `tesslane/chart-table` (PR 6950's fix pass) with a scratch
probe beside `crates/mesh/tests/reach_probes.rs`.

## What is unreached

On the spindle row, nothing past the lane choice has run on a body: the
row's lattice steps (`cap_angular` of the torus steps at a signed major
radius), its certificate (`cert::cert_torus` read at `|R + r·cos φ|`'s
larger lobe), its two apexes as singular points (`Chart::poles`, read
as the row's ends), and the chord pass's speed bound on a spiric or
projected image on a spindle chart.

## What would reach it

A split or a boolean that admits a spindle operand: the split's star
walk taking a spindle sector, and the boolean's operand roster taking a
spindle face against a plane. The first body that does is the row's
first fixture: a lemon split by a tilted plane, meshed at three δ with
`reach_probes`' geometry check (volume, winding against the surface's
own normal, sampled deviation, and the shape bound).

## Seam copies on the spindle arm are admitted untested (LATHE, 2026-11-23)

Since `lathe/seam-twice-remnant` (PR 7473) the spindle arm, like the
sphere's, admits a trimmed face whose loop walks its seam both ways:
`singular_row_shape` no longer refuses `SeamTwice`, and
`trimmed::repeat_columns` keeps #678's column shape off the copies. No
body reaches that on the spindle row either. The first fixture this row
asks for should include a cut whose remnant keeps the sheet's seam (the
plane clear of the seam meridian, so the seam survives into a trimmed
face), meshed as above.

## Still unreached, and a thin lemon is the next fixture (TESSLANE, 2026-12-05)

Re-measured on `tesslane/thin-lemon-band` (main 48454945ffc plus the
curved lane's row floor for a wrap strip with both rows singular): the
thin lemons `(R, r)` = `(−9.9999, 10)`, `(−0.99999, 1)` and `(−0.999, 1)`
revolved full, `topo::boolean::subtract` by a plane slab tilted across
the band and by a rod through it, refuse at the operand gate,
`CurvedPairUnsupported { site: OperandGate, kind: Spindle, other_kind:
Plane }`, all six. When a door admits a spindle operand, the first
fixture should include a lemon whose span is under the trimmed lattice
step and whose cut leaves a two-apex strip, the shape the curved lane's
`meridian_rows` floor answers: the trimmed lane has no such floor of its
own, and whether its lattice lays a node there is unmeasured.

## The gate refuses fewer pairs, and still builds no trimmed face (2026-12-23)

The operand gate asks per pair whether the two faces' covers meet
before it refuses a kind, so "all six booleans of the lemon with a brick
refuse" holds of a brick that may reach the lemon. A lemon apart from its
partner now unites with it, its face whole
(`sweep`'s `a_ball_beside_a_lemon_unites`). No door trims a spindle face,
so the row's subject stands.
