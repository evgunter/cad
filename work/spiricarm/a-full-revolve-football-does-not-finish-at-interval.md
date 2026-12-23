---
id: a-full-revolve-football-does-not-finish-at-interval
kind: issue
title: A fully revolved football does not finish at Interval: the apex turn between its π-bands' meridians, half a turn, is undecided (props_sheet_apex_turn)
status: closed
opened: 2026-11-25
closed: 2026-12-23
priority: P1
cost: M
pr: 9908
branch: spiricarm/football-apex-turn
---


## Finding

Found by lane `embedwalk-spindle` (2026-11-25) while writing
injectivity rows for a spindle sheet at both scalars.

The lemon of `R = −0.5, r = 1` about the sketch `y` axis (the arc from
`(0, −h)` to `(0, h)` through the circle's widest point, closed down the
axis, `Revolution::Full`) builds at `Interval`, but
`sweep::test_support::taken::<Interval>` refuses it:

```
NotFinished { findings: [VolumeUncomputable { solid: SolidKey(1v1),
  source: Face { face: FaceKey(1v1), source: Escalated { cause:
  Indeterminate { margin: MarginDiag(Enclosure { lo: -1.570796326794903,
  hi: 1.570796326794903, .. }), .. predicate: Some("props_sheet_apex_turn") },
  check: Inventory } } }] }
```

At `f64` it finishes (`sweep::all the_football_revolves::the_football_and_the_apple_revolve`
reads it at `f64` only). `geom_brep::props::curved`'s
`sheet_apex_jumps` decides the turn between the arriving and departing
meridians' half-planes at an apex (`turn_about`, metered by the lesser
of their radial levers) and refuses a turn in the band of zero. Untraced past the
payload: the margin's enclosure is `[−π/2, π/2]`, straddling zero. A
full revolve's two π-bands meet at each apex on meridians half a turn
apart, which is where an angle's sign is least determined, so that is
the first place to look; the enclosure's width says the margin is not
the bare turn.

Whether every Interval full revolve of a sheet from apex to apex meets
it is not measured; this lemon does.

## Closed

**The trace.** The margin is `turn × lever`: the lever is the lesser
radial reach of the two meridians' middle points, `0.5` on this lemon
(`R + r`), and the turn is `turn_about`'s `atan2(cross, dot)` between
their half-planes. Half a turn puts `dot` negative and `cross` at zero,
on `atan2`'s cut, and at `Interval` an enclosure of `cross` that holds
both signs reads the cut's whole hull, `[−π, π]`. So the width is the
branch cut's, not the turn's rounding: `π × 0.5 = π/2`. The sign was
only asked to pick the copy of the turn the face's side takes, and at
half a turn both copies are the same `±π`.

**Where it stands on this head.** The fully revolved lemon, slim lemon,
apple and small apple all finish at `Interval` before this change, at
ε 1e-9: a full revolve's sheet wall is one band with a wrap edge (PR
7414), so its loop has no junction between two meridians. The shape
lives on in the lune revolved by half a turn: `Revolution::Partial(π)`
at `Interval` (`Interval::pi()`, either sign) refused
`props_sheet_apex_turn` with the same enclosure (`[−π/2, π/2]` on the
lemon, `[−π·0.1, π·0.1]` on the slim lemon, `[−1.4π, 1.4π]` on the
apple, `[−π, π]` on the small apple) at ε 1e-6, 1e-9 and 1e-12. At
`f64`, and at `Interval`'s point `π` (`from_f64(PI)`, short of the true
`π`, so its sine has one sign), it finished.

**What landed.** `sheet_apex_jumps` reads the turn taken the way the
side says on the branch whose cut is the zero turn
(`Azimuth::about(Quarter(±2))`), and decides that zero on the unsigned
turn, `Azimuth::of(|cross|, dot).about(Quarter(1))` in `[0, π]` with no
cut, under the same name (`props_sheet_apex_turn`, still refusing
`DegenerateFace` in the band). Half a turn reads clear of both.

**Pinned by** two rows of `sweep`'s `the_football_revolves`, each
finishing the four footballs at `f64` and `Interval` and measuring
them against Pappus: `a_football_revolved_whole_finishes_at_both_scalars`
(the row's own subject, which had no `Interval` row) and
`a_football_revolved_half_a_turn_finishes_at_both_scalars` (by `±π`,
`T::pi()`; in the slow set at 3.1 s). The second was red before the
change at ε 1e-6, 1e-9 and 1e-12 (the lemon by `π` at `Interval`) and
is green after at all three.

**The sweep** (an `atan2` turn whose sign is decided to pick a copy,
in `crates/geom-brep/src/props/`): `turn_about` callers, the
`Period::angle().length()` copy sites, and `// atan2: turn` markers.
- `sheet_apex_jumps` (`props_sheet_apex_turn`): fixed.
- `cone_loop_winding`'s ellipse thirds (`props_cone_arc_turn`): each
  third of a section ellipse turns less than `2π/3`, clear of the cut;
  not this class.
- the cone apex lobes' azimuths: already read about a quarter chosen by
  the decided sine (`Azimuth::about`); the shape this fix takes.
- the joints' short turns (`turn_about` in the cone, torus and
  revolution chart loops): between the ends of two edges at one point,
  so near zero; nothing decides their sign.
- the sphere loop's corner turns and `triangle_solid_angle`: summed,
  not sign-decided; a corner of `π` is a cusp.
A second pass for the blind spot (a sign decided by `Margin` on a
variable named for a turn or angle, across `crates/*/src`) found
`dihedral_side`'s crease fold (a norm), `boolean::reduce`'s
`corner_within_pi` (decides the sine, then the cosine, no `atan2`) and
`curve_face::pose`'s graze side (not a turn): none of this class.
