---
id: a-partial-revolves-cut-cone-refuses-departure-with-no-focal-row-on-its-section-arc
kind: issue
title: A partial revolve's frustum cut by a tilted plane refuses Departure after about 35,000 splits: its section arc on the cone is no focal row, so nothing of the cone's readings is reached
status: closed
opened: 2026-11-30
priority: P1
cost: M
closed: 2026-12-09
---



## Finding

From `embed/cone-image` (2026-11-30), measured on the landing branch at
`c4b7aaf991` with that unit merged; not traced.

**The bodies.** The profile `(0,0) (0.7,0) (0.31,0.9) (0,0.9)` revolved
about `y` by `Revolution::Partial(θ)`, θ = 1.2, 2.5, 4.0 and 5.5, then
split by `topo::splitting::split` with the plane through `(0, q, 0)`
whose normal is `y` tilted `phi` toward azimuth `psi`: `(q, phi, psi)`
= `(0.43, 0.3, 0.7)` both sides, `(0.43, 0.3, 0.0)` above,
`(0.86, 0.3, 0.7)` below. Sixteen bodies; all build, each with one cone
face and 5 or 6 faces.

**What they read.** All sixteen refuse
`Uncertified { Departure }` across an edge at `f64`, after about 35,000
splits each (e.g. θ = 1.2, the first cut: pair `1v1`/`7v3` across
`Edge(8v1)`, 24,427 cells discharged, 35,018 splits, 50 certified).
They are valid bodies.

**As far as it is known.** Nothing of a cone's section readings is
reached: a counter at the focal extent (`row_of`), at the line's corner
and at the focal form read 0 on every one, where a full revolve's cut
cone reads the extent once per face. So the section arc's row on a
partial revolve's cone is not a `FocalSection` image
(`geom_brep::Pcurve`); which image it is, and which pair and exit
refuse, were not printed.

**Band P1**: an everyday body (a wedge of a frustum, cut) the
certificate refuses; and if the arc is minted as another image kind on
a partial revolve than on a full one, that is one logic spelled twice.

## What a fix needs

The trace first: the section arc's pcurve kind and carrier on the cone
face, the refusing pair's two presentations and their exits. If the arc
is a `Projected` or fitted image, either the mint gives it the focal
row a full revolve's gets, or the row
`curved-presentation-reads-plane-and-cylinder-images-only` takes it.

## Re-measured on main (2026-12-09, embedcone/cut-remeasure)

**Answered: the row closes.** On main every one of the sixteen bodies
holds, in every pose, at both scalars, and the section arc on the
partial revolve's cone face is a `FocalSection` row.

Measured on `embedcone/cut-remeasure-measure` (main `c090d42943` with the
census door harness and read-only prints; `tmp_row1_partial_revolve_cuts`
in `crates/sweep/tests/self_intersection_proves_injectivity.rs`, release
build, ε default; the same 128 verdicts on main `40a4c3e886`). The bodies
are this row's: the profile `(0,0) (0.7,0) (0.31,0.9) (0,0.9)` revolved
about `y` by `Revolution::Partial(θ)`, θ = 1.2, 2.5, 4.0, 5.5, split by
`topo::splitting::split` with the four cuts below. Each is asked through
`topo::clearance::embedded` as built, turned 0.7 about a generic axis, a
hundred out, and mirrored (rows completed), at `f64` and at `Interval`.

**The rows.** On every body, in every pose, the cone face stores one
`FocalSection` row for each section arc (an `Ellipse` carrier), and
`Harmonic` rows for its rim circles and its two end rulings. Where the cut
runs out through the top cap past a half turn (θ = 4.0 and 5.5, the cap
cut), the cone face holds two section arcs, both `FocalSection`. No
`Projected`, fitted or general row is minted on a partial revolve's cone
face. For example, θ = 1.2, the first cut: cone `7v3`, rows `20v1`
Ellipse FocalSection, `3v1`/`8v1` Line Harmonic, `5v1` Circle Harmonic.

**Verdicts** (128 asks: 16 bodies × 4 poses × 2 scalars). All are
`Embedded`. The table gives splits as `f64` / `Interval`:

| θ | cut `(q, φ, ψ)`, side | as built | turned | out | mirrored |
|---|---|---|---|---|---|
| 1.2 | (0.43, 0.3, 0.7) above | 36 / 45 | 72 / 93 | 36 / 45 | 84 / 105 |
| 1.2 | (0.43, 0.3, 0.7) below | 29 / 38 | 67 / 83 | 29 / 38 | 77 / 96 |
| 1.2 | (0.43, 0.3, 0.0) above | 37 / 46 | 66 / 90 | 37 / 46 | 79 / 101 |
| 1.2 | (0.86, 0.3, 0.7) below | 43 / 58 | 72 / 94 | 43 / 58 | 91 / 114 |
| 2.5 | (0.43, 0.3, 0.7) above | 79 / 95 | 104 / 123 | 79 / 95 | 232 / 259 |
| 2.5 | (0.43, 0.3, 0.7) below | 78 / 99 | 104 / 128 | 78 / 99 | 208 / 244 |
| 2.5 | (0.43, 0.3, 0.0) above | 79 / 96 | 129 / 152 | 79 / 96 | 215 / 248 |
| 2.5 | (0.86, 0.3, 0.7) below | 64 / 84 | 118 / 142 | 64 / 84 | 116 / 140 |
| 4.0 | (0.43, 0.3, 0.7) above | 88 / 91 | 258 / 271 | 88 / 91 | 274 / 290 |
| 4.0 | (0.43, 0.3, 0.7) below | 99 / 104 | 231 / 258 | 99 / 104 | 245 / 271 |
| 4.0 | (0.43, 0.3, 0.0) above | 97 / 101 | 263 / 276 | 97 / 101 | 283 / 299 |
| 4.0 | (0.86, 0.3, 0.7) below | 130 / 147 | 200 / 225 | 130 / 147 | 213 / 238 |
| 5.5 | (0.43, 0.3, 0.7) above | 166 / 190 | 374 / 407 | 166 / 190 | 422 / 458 |
| 5.5 | (0.43, 0.3, 0.7) below | 208 / 216 | 416 / 421 | 208 / 216 | 424 / 429 |
| 5.5 | (0.43, 0.3, 0.0) above | 228 / 228 | 461 / 461 | 228 / 228 | 506 / 539 |
| 5.5 | (0.86, 0.3, 0.7) below | 194 / 219 | 372 / 403 | 194 / 219 | 375 / 396 |

On `40a4c3e886` the census door (`TMP_GATE`, every finished body's solid
asked at its finish) also read all 456 intermediate bodies of these runs
`Embedded`.

**What moved.** The refusals after 35,000 splits were measured on
`c4b7aaf991`, where the counters at the focal extent, the line corner
and the focal form all read 0. Main now mints the section arc's focal
row on a partial revolve as it does on a full one, and EMBED's third
landing reads that row: at the line corner (`injective::reading_in`'s
line arm) and in the face's extent. Which landing moved the mint was not
traced. The row's question is answered by the rows above: the arc is a
focal row, so a missing focal row is not the cause on main.

Not measured: ε rows other than the default.

## Closed (2026-12-09, EMBEDCONE orchestrator)

Answered on main (the section above): every section arc on the partial
revolve's cone face is a `FocalSection` row, and all 128 asks (16 bodies,
four poses, both scalars) are `Embedded`. No refusing pair is left.
