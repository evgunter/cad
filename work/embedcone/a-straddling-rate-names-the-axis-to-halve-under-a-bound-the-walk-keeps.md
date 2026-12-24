---
id: a-straddling-rate-names-the-axis-to-halve-under-a-bound-the-walk-keeps
kind: issue
title: A rate that straddles zero names the axis whose term dominates its width, under a bound the walk keeps on how far it follows a hint
status: open
opened: 2026-12-10
priority: P3
cost: M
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

## Tried and not merged: no bound in the reading alone holds (2026-12-10, embedcone/rate-axis)

Lane `embedcone/rate-axis` built the axis through PR 8901's `Refine`
channel and measured it on hosted `probe.yml`. A gate harness
(`embedcone/rate-axis-harness`, kept, not for merge) asks the verdict
door of every finished body and logs each answer with its splits and
named-axis splits. Before: sweep 48558073648, mesh 48558087217, the five
sliver poses 48562006686. **No candidate both clears shape A and keeps
the slow set's verdicts, so none is merged**; PR 8907 carries only the
non-dyadic sliver pose and the exit traces.

| candidate | the rule | shape A | what broke |
|---|---|---|---|
| V0 | the wider-spread axis always named, `LEAN` kept | — | starves: mesh 48561441505, the unit funnel cut off at 7 of 84 asks with 326,670 named splits, the torus ring 7 of 108, the cone met on its axis 5 of 60 |
| V1 | the wider spread named where the rest clears zero | clears | sweep 48561195801, mesh 48561209365: box-edge census 16 → 63, 16 → 63, 80° cone 6 → 21, small box 0 → 4, edge ending 0 → 2 (one-axis chains to depth 40 at the apex); torus ring `Pairs` |
| V2–V4 | the axis across the zero side, named where the rate on the side clears zero by more than `|n·Φ_ww|·width/2⁶` (`halving_across`); V3/V4 read it lazily | clears | the census sweep (48565821367, 48569026704, 48574714131) moved only toward embedded: the 30° plane 2 → 0, `r1_other_half_angles` 16 → 8, `r1_partial_windows` 58 → 25, the thousandth sliver 8 → 6 of 10. But PR 8907's slow set failed four tests main passes (run 48591826741; main 48598882725 passes them, the axis switched off 48599042227 passes them) |
| fix1 | V4 naming only a side zero, not a curve or a point | clears | 48600416319: the crossing rods pass again; the torus, the ball and the bracket still fail |
| fix2 | fix1 naming only where halving the cell halves the piece | clears | 48607967316: no change |
| fix3 | the strip `2⁻⁶` wide beside the zero side must sign the departure's sine itself, and the cell be no narrower across than along in metres (branch `embedcone/rate-axis-fix3`) | **lost** (48617842661: the thousandth sliver back at the edge's departure) | torus, ball, rods pass; the bracket's mirrored budget refusal names other faces |
| fix4 | fix3 with the narrowness allowed to `2⁶` (branch `embedcone/rate-axis-fix4`) | clears | 48619927812: the torus refuses `Uncertified` at an edge at 754 splits; with `2²`, `2³`, `2⁴` the torus still fails (48621250774, 48621451684, 48621616891) |

**The four slow-set regressions and their mechanisms** (V4; traces on
`embedcone/rate-axis-depth-trace` and run 48611766120):

- `a_torus_cut_off_its_axis_holds_across_its_spiric_caps`: `Budget(Pairs)`
  with 65,129 of 65,771 splits named. The torus cells' departure across
  the spiric edge at `v = 0.3` straddles; the rate on that side is clear
  (`0.478`), so `v` is named again and again while `u`, which the pair
  needs halved, never is.
- `a_filleted_corners_ball_holds_against_a_face_at_its_pole` (Interval):
  `Uncertified` Departure at a vertex, a chain of named halvings toward
  the sphere's pole: the cell's rate is signed there but its departure
  sine still straddles, so halving signs nothing.
- `the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`
  (turned): `Budget(Pairs)`.
- `the_bracket_a_hair_short_of_its_bands_crossing_is_embedded_as_built_and_placed`
  (mirrored): the budget refusal names other faces than its pin.

Shape A needs an axis named on a cell already narrower across its
ruling than along it in metres (fix3 loses it); the torus fails as soon
as a named axis may thin a cell even `4×` past the walk's own rule. The
bound read off the presentation alone does not hold.

**Cost: none.** The notched rod read 1.4–1.5× slower in the census
sweep, but with identical splits, and asked alone it does not: with
timers on every touched function (48579027119 before, 48579014774 after)
the Interval gate reads 3.1 → 3.0 s, the new path under 0.1 s of 7.4 s.
Run eight times in one process with the axis switched on and off in turn
(48582427440) it averages 9.35 s on and 9.36 s off.

**Three ways on**, a design fork:

- **(a) a bound the walk keeps**: follow a named axis only to some depth,
  or some number of times along a cell's lineage, a field on
  `clearance.rs`'s `CellPair` (EMBEDWALK's walk ground, beside PR 8769);
- **(b) cone faces only**: the rate across a ruling is the case named,
  a rule on one surface kind;
- **(c) fix3**, which keeps every slow-set verdict and gives up shape A,
  so names nearly nothing.

Whichever is taken, the bracket's mirrored pin moves (its budget
refusal's faces), and the thousandth sliver's next exit was
`a-cone-plane-cell-pair-touching-beside-the-apex-is-never-read-as-touching-and-halves-along-the-ruling-to-the-depth-floor`
(closed: that sliver is embedded now).

## 2026-12-10 — the fork's answer: not needed for shape A

The three-designer fork converged on `a-cells-depth-floor-is-read-off-its-own-area-not-one-count-per-pair`:
A was short of halvings, not of an axis. On top of that floor a grounded rate
channel (designer B's C2: a transversal strip that signs, parts the pair, and
nothing else missing) moves no verdict but saves 20–45% of splits on four apex
rows (runs 48643185525, 48642817797, 48643302665); a chart-coordinate cut without
B's clauses regressed 33 asks (run 48643326496). If built, it is a cost unit:
B's claim as its license, carried in chart coordinates (named only on
`Map::Chart`, or as an `(axis, parameter)` cut the walk checks lies inside the
cell). The tangent-parallel torus chain (run 48632208619) is the case any such
channel must refuse to name.

- 2026-12-11 — the floor it was parked on landed (PR 8930). Open at P3 as an optional cost channel: its license is a measured cost the floor leaves (the witnesses in PR 8930's body), not a verdict.

## Two witnesses outside the cone (EMBEDWALK lane `curved-traces`, 2026-12-16)

EMBEDWALK's
`a-thin-curved-sliver-holding-both-shared-edges-is-halved-along-its-length-until-its-cells-are-as-short-as-it-is-wide`
traces two `Budget(Pairs)` refusals that reach both of this row's
grounds. Both are hosted probes on main `3bd6ef169f`, MEASUREMENT ONLY.
- **The `(Some, Some)` case.** In `review_curved`'s cylinder–plane
  lens (run 49920484658), the wall names `u` (`Local(Some(U))`) and the
  plane names nothing (`Local(None)`). `Refine::of` drops both, and
  about 41,000 splits halve the 0.3 m length.
- **A straddling sine across a zero side.** It appears on that lens
  once each pair holds one edge, and on the torus cap above a plane at
  `δ = 5e-7` (run 49920616524). The sine reads `[≈0, θ]` on a cell
  whose far side is where the faces run parallel, and the walk halves
  along the length.

That row argues these rules alone likely do not fit the budget there,
because the ball-based `Local` keeps the far edge in reach until cells
are as short as the sliver is wide.
