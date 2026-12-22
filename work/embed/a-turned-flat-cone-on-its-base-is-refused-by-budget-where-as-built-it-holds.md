---
id: a-turned-flat-cone-on-its-base-is-refused-by-budget-where-as-built-it-holds
kind: issue
title: a valid flat cone on its base disc holds as built and is refused Budget { Pairs 65536 } turned, at both scalars: its verdict depends on its pose
status: closed
opened: 2026-12-06
priority: P1
cost: H
branch: embed/flat-cone-routed
closed: 2026-12-20
---


## Finding (embed/wedge-clears, 2026-12-06)

The body: the triangle `(0,0) (1,0) (0,h)` revolved a full turn
(`sweep::revolve`, about the sketch `y` axis), ε 1e-9. Tier 3 passes it.

Read (sweep's `injective` helper, budget 65 536), at f64 and Interval,
on main `2c29c86cc` and on `embed/wedge-clears` alike:
- as built: `Holds` at its root (0 splits), at `h = 25ε` and `500ε`;
- the sketch plane turned about `(0,0,1)` by 0.3, `(1,0,0)` by 0.7,
  `(1,2,3)` by 0.9 and `(3,−1,2)` by −1.3: `Refused(Budget { Pairs
  65 536 })` on cone × disc, at `h = 500ε` in all four turns, and at
  `h = 25ε` in all four on `embed/wedge-clears` (main convicts two of
  them instead: `main-convicts-a-flat-cone-on-its-base-of-crossing-where-its-faces-part-within-the-band`).

So the verdict of a valid body depends on its pose. Not traced: which
pairs the turned walk spends its budget on, or why the root certifies
as built and not turned.

## Re-measured (2026-12-20, EMBED measurement lane)

On `origin/main` `faae27bf1b` (near-run in), gate profile (dev,
opt-level 1). Probe: an ignored scratch row beside
`self_intersection_proves_injectivity.rs` that builds the row's cone
(`a_flat_cone_on_its_base_is_never_told_it_crosses`'s builder, `h` a
parameter) and asks the file's `injective` helper (every face, depth
40, 65,536 pairs, the near-run asks included). There is also a scratch
split trace in `clearance.rs`. Neither is committed.

**(1) The witness**, ε 1e-9, f64 and Interval alike:

| h | as built | turned 0.3 about z | 0.7 about x | 0.9 about (1,2,3) | −1.3 about (3,−1,2) |
|---|---|---|---|---|---|
| 25ε | `Holds`, 0 splits | `Budget{Pairs 65536}` cone 2v1 × disc 3v1, 65,533 splits, 22–27 s | same | same | same |
| 500ε | `Holds`, 0 | `Holds`, 55 splits | `Holds`, 55 | `Holds`, 205 | `Holds`, 157 |

**(2) What moved.** At `h = 500ε` the turned cone now holds in all four
turns. Likely by framed-support (PR 8643, the cell's support in the
carrier's frame); not bisected. At `h = 25ε` nothing has moved.

**(3) Cause (25ε, turned 0.3 about z, f64).** All 65,533 splits are
certificate splits of the one pair cone `2v1` × disc `3v1`, arm
`Departure`, shared `Edge 3v1` (the base circle), every one **routed**:
no shared cell is near the cells, and distance did not clear them.
None is a distance split. They reach pair depth 20 to 31. At depth ≥ 28
the cone cells lie at slant `|v|` 0.6 to 0.9 (radius about the same),
all round the turn (`u` over `[0, 2π]`), 0.012 to 0.025 rad by 0.008 to
0.016 m. That is 0.1 to 0.4 m in from the circle, where the cone stands
`h·(1 − r)` = 2.5e-9 to 1e-8 over the disc: **inside the band of the
disc, off what the two share**. Distance cannot clear such a pair, and
only the certificate can. On a routed pair it reads `injective::strip`
and then `certify_pair_in` → `departure` → `first_order`
(`injective.rs`). Its one-signed reading of the cone's side of the disc
plane (rate `−h` along the slant, a sine of 2.5e-8) is decided in no
cell turned, and at the root as built. I stopped there: which of
`first_order`'s separators is read, and whose enclosure straddles, was
not logged. The pose dependence (root certified as built, axis-aligned
normal; nothing turned) has the shape of PR 8643's world-coordinate loss
(`r·Δu²` ≈ 1e-4 here, against a rate of 2.5e-8). That is unmeasured.

**(4) Class (c), a unit of its own:** trace `first_order`'s reading of a
routed pair whose cells lie inside each other's band away from the
shared edge, then read the cone's departure sign off the disc's plane in
the carrier's frame, as PR 8643 did for the support. It does not wait on
an in-flight unit as far as measured. no-run-gate removes the
certificate's lever gate, but the stuck reading here is a sign whose
enclosure does not narrow, and that branch was not run on this body.

**Same-base reading against no-run-gate (2026-12-20).** `embed/no-run-gate` head `72682e4ba2` alone, against its merge-base with main, `c91b10709d` (2026-12-13), both in the gate profile with the same scratch probes: at 25ε, turned 0.3 about z, both refuse `Budget { Pairs 65536 }` on cone × disc at f64 and Interval. Certificate splits on the pair fall from 414 to 182; the rest are distance splits, which the base does not log, so where the walk stops was not compared further. At 500ε all four turns hold on both. The verdict does not move, so the lever is not its cause.

## Closed (embed/flat-cone-routed, 2026-12-20)

**The cause, measured.** Probe: an env-gated trace in `first_order`'s carrier
arm, on the gate profile. As built, the root pair (the disc's carrier
against the cone, presented by its side on the base circle) reads
`n·Φ_u = [0, 0]` and `n·Φ_v = 2.5e-8` to a rounding, and certifies with
0 splits. Turned 0.3 about z, both read `±0.5646`. That is
`2·sin 0.3·cos 0.3`: the `cos u`/`sin u` terms of `n·radial(u)` read per
world component over the whole turn, which do not cancel. So it never
signs, and the walk splits.

The routed cells it then makes are inside the disc's band. Over the
last 0.4 of the run the cone stands under the 1e-8 band, about 7e-9 at
the cells sampled. With no zero there, those cells are read by value
against the band and certify in no frame. A reading grown to the rim
would certify them, but the strip is built for lines only
(`a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip`).
It is not needed here, because the root certifies.

**The fix.** A linear separator's partials over an analytic cell are read
in the carrier's frame, `geom::Surface::jet_along`, through `rates_on` and
the sites listed in
`a-presentations-rate-along-a-cell-reads-the-charts-partials-in-world-coordinates-before-the-separators-gradient`,
which stays open for the norm shape and curved separators. The witness
is `self_intersection_proves_injectivity::a_flat_cone_on_its_base_holds_in_every_pose`:
`Holds` at four turns, f64 and Interval. At the cone the row first
asked (25ε), before main's contact reader refused that revolve turned at
Interval, it took 1.2 s in the gate profile and certified turned 0.3
about z after 39 splits (0 as built); at 500ε, turned, 31. The row now
asks 100ε, the thinnest the revolve builds turned at Interval
(`work/embedsmooth/a-turned-flat-cone-at-interval-is-refused-sliverjoin-by-the-contact-readers-touch.md`):
0.95 s alone in the gate profile, 0 splits as built and 31, 23, 52 and 52
in its four turns, the same at f64 and Interval.
