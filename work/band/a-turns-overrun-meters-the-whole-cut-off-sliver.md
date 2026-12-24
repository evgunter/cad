---
id: a-turns-overrun-meters-the-whole-cut-off-sliver
kind: issue
title: "blend: a turn's overrun is metered as the far band's whole cut-off sliver, so it refuses features it clears and a short near edge, and never carves a feature wholly inside it"
status: open
opened: 2026-10-13
priority: P3
cost: H
---


At a turn's overrun, `turn_plan` (`crates/sweep/src/blend/open/planar.rs`)
plans the far band `k` cut off at the near band's face of L, `Fⱼ`,
through `cut_off_plan`, and hands that cut-off's whole sliver to the ring
pass (`crates/sweep/src/blend/surgery.rs` `blend_surgery`, the `turns`
chain into `ring_clearance_pass`, arm (c)). The README's turn clause
(`crates/sweep/README.md`, "metered as band `k`'s cut-off sliver
(arm (c))") is what that implements. Two reviews of PR 4926 measured
what it buys.

**It refuses features clear of everything the overrun takes.** The
whole sliver's bound `Ω` on `Fⱼ` is, at the bracket's `y = 0` corner
(`operands::leaning_turn(−1)`, `d = 0.1`, the wall frame `(along L,
across)` from the vertex), the triangle `(0, 0)`, `(√2·d, 0)`, `(0, d)`,
far larger than the overrun `(d, 0)`, `(√2·d, 0)`, `q = (d, (1 − 1/√2)·d)`.
A round boss of radius `0.004` at `(1.15·d, 0.4·d)` stands `0.13·d` past
the overrun chord's line and `0.11·d` past band `j`'s trimline, so
nothing the chamfer takes reaches it, yet it refuses `RingClearance`
(`bounded: true`) at the wall. Pinned by
`band_turn_overrun_oracles::a_boss_clear_of_the_overrun_inside_the_far_bands_sliver_refuses`.
The far band requested alone (a plain cut-off at the same wall)
refuses the same boss the same way, so the conservatism is the chord
sliver's bound; the overrun inherits it over a region it does not cut.

**It carries no refusal the reach does not already make.** Mutant: the
turn's sliver dropped from the ring pass (`.filter(|_| false)` on the
`turns` chain). With it:
- the clear boss above builds, at the feature-free `ΔV`;
- a boss in the overrun, a hole in it, a boss and a hole straddling the
  overrun chord all still refuse, as a definite `FaceClearance` from
  predicate 2's reach (`blend/reach.rs`), whose cap stays at `Fⱼ`;
- a void touching no face over the overrun refuses `WhollyInside` from
  the reach either way;
- features clear of the overrun still build exactly.

No row of the suite, nor either review's probes, found a feature only
arm (c) refuses; a flush or imprinted ring only arm (c) would see is
not ruled out.

**The fillet** (both reviews of PR 4962) hands arm (c) its own round
sliver, and the same mutant leaves every fillet feature row passing
(`band_turn_overrun_fillet::features_in_and_around_the_overrun_refuse_or_build_as_their_regions_say`,
`a_void_in_the_overruns_volume_refuses`,
`band_turn_overrun_fillet_model::features_about_the_arc_build_clear_and_refuse_where_they_straddle`):
straddling pins refuse through the reach (`FaceClearance` or
`FaceClearanceUncertified`) instead of `RingClearance`. So for the
fillet too arm (c) carries no refusal of its own. Its over-refusal did
NOT reproduce for the fillet at the bracket's `y = 0` corner: bosses and
holes inside the far band's circle clear of the arc, below `q` and
right of the circle build at the feature-free `ΔV` (`|Δ| ≤ 4.4e-16`),
because the round sliver beyond the overrun lies in band `j`'s strip
there. The bound's cost is the chord sliver's.

**Options.** Meter only the overrun's own triangle (`p_j`, `p_k`, `q`),
as a region of its own
or arm (d) widened past band `j`'s strip (the step-2 fork 3(b) in
`a-non-isosceles-turn-overruns-past-the-mitre.md`), which keeps a meter
on `Fⱼ` without the bound's cost; or drop the turn's sliver from the
ring pass and let the reach meter the overrun alone. Either changes
what the README's turn clause says arm (c) meters, so it is a revision
for Ev. The same choice settles
`an-overruns-sliver-refuses-a-short-near-edge` (merged below), whose refusal is this
sliver's foot on the near edge.

Moved from BANDMETER to BAND on 2026-11-20, by `git mv`, when BANDMETER merged into BAND: BANDMETER held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one BAND carries.

## Merged from `an-overruns-sliver-refuses-a-short-near-edge` (2026-12-24, tracker clean-up)

*blend: a turn overrun's sliver refuses FOOT_INSIDE_A_FACE where the far band's trimline meets the near edge past its far end*

A turn's overrun, chamfer or fillet, is metered as the far band `k`'s whole cut-off
sliver on the near band's face `Fⱼ` (`crates/sweep/src/blend/open/planar.rs`
`turn_plan`, through `end_face.rs` `EndCut::plan`). That sliver's feet
are `p_k` on L and `E`, band `k`'s trimline on the shared face `S` met
with the near band's requested edge `eⱼ`; `EndCut::plan` runs
`foot_param` on both, so `E` must lie strictly inside `eⱼ`'s span.

`|VE| = d / sin θ_S`, `θ_S` the shared face's angle at the vertex, while
band `j`'s own strip on `S` needs `eⱼ` only past the trimlines' crossing,
whose projection on `eⱼ` is `d·(1 + cos θ_S) / sin θ_S`. Past `θ_S = 90°`
the first exceeds the second by `−d·cot θ_S`, so an `eⱼ` between the two
(at `θ_S = 150°`: between `0.27d` plus its far station's setback and
`2d`) builds band `j` yet refuses the overrun `FOOT_INSIDE_A_FACE` at
the vertex, a refusal no geometry of the overrun calls for (the overrun
lies between `p_j`, `q` and `p_k`, far from `E`).

**Executed** (both reviews of PR 4926), pinned by
`crates/sweep/tests/band_turn_overrun_oracles.rs`
`a_short_near_edge_refuses_foot_inside_a_face_where_the_overrun_fits`:

- **A hexahedron**: the leaning prism at `s = 0.4` with its top tilted
  (`z ≤ 1 + 0.2x`), met with a front wall `y ≤ 0.3z + c·x`, `d = 0.1`,
  the near band's edge (top ∩ wall) shortened by moving the back face
  in. At `c = 1` (`θ_S ≈ 136.1°`): near edge `0.15` builds exactly;
  `0.13` and `0.11` refuse `FOOT_INSIDE_A_FACE`; `0.09` refuses
  `FaceClearanceUncertified`. At `c = 1.8` (`θ_S ≈ 151.3°`) it refuses
  from `0.20` down to `0.13`.
- **A cone** `φ = (60°, 90°)`, `γ = 150°` (`θ_S ≈ 138.6°`,
  `|VE| ≈ 0.151`), `band_turn_overrun_verdict::corner`, its near edge
  `e₂` cut short by the plane normal to it at `ℓ`: `ℓ = 0.12` and
  `0.14` refuse `FOOT_INSIDE_A_FACE` at the vertex while the near band
  alone builds; `0.16` builds; `ℓ ≤ 0.1` refuses `FaceClearance`
  first.

**The fillet too** (both reviews of PR 4962; pinned by
`crates/sweep/tests/band_turn_overrun_fillet.rs`
`a_short_near_edge_refuses_foot_inside_a_face_for_the_fillet_too`):
the same hexahedron at `c = 1`, near edge `0.40`, `0.30`, `0.25`,
`0.22`, `0.20`, `0.18` and `0.16` builds at the fillet oracle; `0.14`
and `0.12` refuse `FOOT_INSIDE_A_FACE` while the near band alone builds,
and the far band takes beyond the near one what it takes on the long
fixture (the fillet oracle, to `1e-10`). The far band filleted alone
refuses the same way there: the refusal is the far band's foot `E`, not
anything the overrun needs.

**The refusals are spurious.** At every one of them the far band's
half-space takes beyond the near band's exactly what it takes on the
long fixture (`vol(B ∩ Hⱼ) − vol(B ∩ Hⱼ ∩ H_k)` equal to `1e-12`), so
the true body is the ordinary overrun. The refusal's text also speaks
of "the end face's plane", which a user who requested a turn never
named.

The fix is a sliver whose `eⱼ`-side rim piece is read on `eⱼ`'s line
rather than its span (the region `Ω` is a closed form over the line), or
the overrun's own triangle as the metered region, which
`a-turns-overrun-meters-the-whole-cut-off-sliver` weighs for its own
reasons; one change can settle both.

## Merged from `a-feature-inside-a-turns-overrun-is-not-carved` (2026-12-24, tracker clean-up)

*blend: a bore or bar wholly inside a turn's overrun refuses, since the overrun's sliver carries no crease, and no item schedules its carve*

### Finding

Ev's band ruling (PR 4963) defines a band's result as `S − R` (convex)
or `S ∪ F` (concave), so a through-feature wholly inside the material a
turn's overrun removes or fills goes with it. It is not built. In
`blend_surgery` (`crates/sweep/src/blend/surgery.rs`, the `CapMeter`
list) a cut-off's sliver is `SliverOrigin::CutOff { crease }`, and a
cycle the end-face meter reads inside it becomes a consumable
`reach::CapRing`. A turn's overrun is `SliverOrigin::Overrun`, which
carries no crease, so a cycle read inside it goes to
`Unclear::unconsumed_inside` and the request refuses.

The reason is in `crates/sweep/README.md`, the planar cut-off clause:
the overrun's sliver is read through the far band's triangle, a bound
larger than the overrun, so an inside reading there does not certify a
cycle inside the overrun. Pinned by
`band_turn_overrun_chamfer::a_slot_through_the_overrun_is_never_consumed`.

Found by the review of PR 5099 (step 2 of the ruling: the concave bar).
The ruling's build order (`a-concave-fill-and-a-whole-shell-inside-a-bands-region`,
steps 3 and 4) does not name it.

### Fix direction

Read the overrun's own region (the quadrilateral, or its round twin)
instead of the far band's whole sliver, so an inside reading certifies
the overrun. Then give the overrun its crease, and check that the
carve's prism reading holds over the mitre-cut prism. See also
`a-turns-overrun-meters-the-whole-cut-off-sliver`, which measured the
same bound's cost on the refusal side.
