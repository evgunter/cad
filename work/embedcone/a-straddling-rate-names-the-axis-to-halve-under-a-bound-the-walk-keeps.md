---
id: a-straddling-rate-names-the-axis-to-halve-under-a-bound-the-walk-keeps
kind: issue
title: A rate that straddles zero names the axis whose term dominates its width, under a bound the walk keeps on how far it follows a hint
status: review
opened: 2026-12-10
priority: P1
cost: M
pr: 8907
branch: embedcone/rate-axis
---

## Finding

From the design fork weighed on 2026-12-10 (draws and reports on
`analysis/design-fork/a-cone-sliver-between-two-zero-rulings`). Shape A's residue
of the apex census row (a cone cell beside one shared ruling, 0.049 wide across
it at depth 40, the departure sine `[−0.053, 0.004]`) is the centred rate's
`n·Φ_uv·Δu` term: only halving `u` shrinks it, and the walk halves `v` by metres.

A probe-only hack in which a straddling rate in `sign_on`'s `departs` names the
axis of the larger of `rates_on`'s two width terms (branch
`embedcone/fork-sliver-80c2a6-zs`, run 48475593454) clears A: the 30° cone 2 → 0,
`r1_other_half_angles` 22 → 4, `r1_partial_windows` 66 → 18, the sliver `1e-3`
past a graze `Embedded` in all four poses. **Followed without limit it starves
other cells:** `r1_a_cone_on_a_cylinder` 1 → 20 (`Pairs`, 1.3 million hinted
splits), the holed plate (`LEAN`'s guard) 8 refuse `Pairs`, the notched rod 1
refuses `Departure`. The hack let a hint pick both the cell and the axis with no
bound; it also matched hints by surface pointer and rectangle overlap, so some of
the regression may be the hack's.

**Open (design):** the bound the walk keeps on how far it follows a rate's hint,
which is the trade `LEAN` already manages for the side. Lands after
`a-split-names-the-axis-its-failed-reading-needs-halved-where-a-cell-holds-two-opposite-zero-sides`,
which builds the channel this rides.

## A possible gap in the channel (2026-12-10, PR 8901's review)

`injective::Refine::of` carries an axis only with its one side. Where both
faces of a pair need a smaller cell (`(Some, Some)`), it gives `None` and
drops both axes, even where one face's reading named one. That may be a
missed case: the 20° sector rod's complement face can hold both seams too.
PR 8901 leaves it as built.

The reviewer found the opposite-zeros ground self-limiting: it stops naming
an axis once the sides are parted, because each half then holds one zero
side. A rate-named axis is not self-limiting in that way, which is why this
row needs the bound the walk keeps. Weigh the `(Some, Some)` case with that
bound, not before it.

## Built and measured (2026-12-10, embedcone/rate-axis)

**The bound is in the reading, not the walk.** A straddling departure
names only the axis across its zero side, and only where halving that
axis is bound to sign it: `injective::halving_across` reads the rate on
the zero side itself (its centred form along the side) and names the
axis where that clears zero by more than the rate's own spread across
the cell (`n·Φ_ww` times its width) halved `RATE_HALVINGS` (6) times.
The cell beside the side that many halvings across reads within that
spread of the side's rate, so a named chain ends in at most six halvings
or a signed cell. `split_by` and `LEAN` are unchanged: the axis rides
`Refine` as PR 8901's does. Where a piece pair is left unsigned beside a
signed partner (`apart_or_straddled`), the first such piece is kept and
its axis read only if the pair splits with no other `Refine`.

**Measured on main's tree** (hosted `probe.yml`, f64 unless named; the
harness `embedcone/rate-axis-harness` asks the verdict door of every
finished body and logs every door's answer with its receipt; not for
merge). Before: sweep 48558073648, mesh 48558087217, the five sliver
poses 48562006686. Three candidates, simplest first:

- **V0, the wider spread always named** (the designers' hack through
  PR 8901's channel, `LEAN` kept): mesh 48561441505 starves as the hack
  did. The unit funnel 6 → 5 refused but with 326,670 named splits and
  asks cut off by the test cap; the torus ring and the cone met on its
  axis likewise. Sweep run cancelled.
- **V1, the wider spread named where the rest clears zero** (sweep
  48561195801, mesh 48561209365): shape A cleared, but the box-edge
  census tests regressed toward refusal (`an_edge_along_the_axis…`
  16 → 63, `an_edge_across_the_apex…` 16 → 63, the 80° cone 6 → 21,
  the small box 0 → 4, the edge ending off the apex 0 → 2), each a chain
  of one-axis halvings to depth 40 at the apex, where the rate across a
  ruling vanishes with `v`; and the ringed torus row ran out of pairs.
- **V2, the axis across the zero side, judged on the side** (sweep
  48565821367, mesh 48565835657; V3, the same read lazily, sweep
  48569026704, mesh 48569035844, identical verdicts and splits). Chosen.
  The head's form (V4: the straddled piece kept, its axis read only
  where `first_order` returns a split) is V3's walk: sweep 48574714131,
  mesh 48574731203, against a same-time before (48574749867,
  48574771276), the same verdicts as above.

**What moved (V2/V3 against before; asks refused):**

| test | before | after | splits |
|---|---|---|---|
| `a_plane_through_a_30_degree_cones_apex_cuts_its_closed_forms` | 2 | **0** | 15,655 → 10,817 |
| `r1_other_half_angles` | 16 | 8 | 248,411 → 148,820 |
| `r1_partial_windows` | 58 | 25 | 563,741 → 418,560 |
| `r1_apex_down` | 4 (edge) | 4 (apex vertex) | 326,585 → 308,797 |
| thousandth sliver (10 poses) | 8 | 6 | |

No ask moved toward a refusal. Every other census, guard and funnel row
read the same verdicts. `r1_a_cone_on_a_cylinder` held at 0 refused
(39,235 → 34,558 splits). The holed plate 17,010 → 13,042 splits (f64
door), the notched rod, the cone cut out through its base, the sector
rod, the thin tube, the windowed tube and the slab rod kept their split
counts exactly.

**The thousandth sliver:** turned now `Embedded` (was `Uncertified` at
the shared edge); as built, out and non-dyadic it refuses
`Budget(Depth)` between the cone and its plane, on the distance path (a
pair sharing no part of the ruling), where it refused at the departure
before; mirrored `Embedded` as before. The millionth sliver's verdicts
are unchanged in all five poses (1,392 to 1,829 splits at `10⁻⁶`).

`r1_apex_down`'s four now refuse at the apex vertex, past the shared
edge's exit: the cells beside the ruling are read, and the walk stops at
the apex.

**`(Some, Some)` in `Refine::of`** is not settled here: no measured ask
needed it (the rate's `Refine` is used only where both faces are
presented and `needs_smaller` named neither).

**Cost.** Inside the gate and door asks, V4 against the same-time before:
`r1_a_cone_on_a_cylinder` 1.16×, the cone cut out 1.04–1.16×, the
holed plate 0.95–1.09×, the sector rod 0.90–1.13×, the wedge 1.14×; the
mesh rows 0.85–0.95×. The notched rod read 1.4–1.5× there with the same
splits, but it shares its runner with 38 other tests in that sweep.
Asked alone (profile runs 48579027119 before, 48579014774 after, timers
around every function the change touches): the Interval gate 3.1 → 3.0 s,
the whole test 12.06 → 11.96 s. The new path costs under 0.1 s of the
asks' 7.4 s: `signed_or_straddled` 75 ms over 9,624 calls (it is
`sign_on`'s body, which took 78 ms before), `apart_or_straddled` 12 ms,
`halving_across` 185 calls at under 0.1 ms; `first_order`, at 7.2 s,
is the same before and after. Two more pairs asked alone on separate
runners read 2.2 → 2.9 s (48580663701, 48580650481) and 3.1 → 3.0 s:
runner noise of that size. So the rod was asked eight times in one
process, the axis on and off in turn (run 48582427440, a throwaway
branch with a switch in `first_order`): 9.35 s on and 9.36 s off on
average, 9.09–9.67 s across all eight. The change costs the rod nothing.
