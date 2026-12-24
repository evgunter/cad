---
id: import-reads-a-chart-singularitys-side-by-the-chart-walk-tier-3-is-to-leave
kind: issue
title: Import reads a chart singularity's side by walk_loop, which tier 3 is to leave for the doors
status: open
opened: 2026-10-31
priority: P2
cost: M
refs: [the-sphere-door-has-no-two-leg-path-so-a-pole-beside-a-slim-lune-reads-in-band, a-loop-the-chart-singularity-walk-cannot-certify-is-exempt]
---

## What

DESIGN `[topology.tiers]` gives a point's place in a face one reading,
the point-in-face doors'. Tier 3's chart-singularity arm reads a sphere
pole's or cone apex's side through them: the face's door at the point,
every surface cycle kept (`boolean::cycle_side`), after
`geom_brep::chart_singularity::place_on_boundary` places it off the
boundary
(`work/restfront/the-sphere-door-has-no-two-leg-path-so-a-pole-beside-a-slim-lune-reads-in-band.md`,
which retired tier 3's use of `locate`'s side reading and of
`walk_loop`). Import shares only `place_on_boundary` with it now.

Step-import's normalization cannot follow tier 3 there
(`crates/step-import/src/normalize/singularity.rs`: `scan` calls
`home::locate`, `holds` calls `home::holds`, `nappe` calls
`home::walk_loop`). It runs on `FaceSpec`s before any `Body` exists, and
the topo doors read keys. So import and tier 3 read one point's side
by two instruments. Where the walk's certified area bound
straddles and a door decides, import can leave a pole the doors place in
the face as no vertex, and tier 3 then refuses the imported body.

## Owed

Import reads the side by the doors' reading: a key-free entry to them
over the spec's loops, or the normalization run after a body is built.
Then `walk_loop`, `holds`, `nappe`'s walk and `Sides` retire from
`geom_brep::chart_singularity`, which retires
the walk's own limits with it (the merged section below). It lands with or after the RESTCURVE row above, never
before it. Filed by RESTCURVE's region-arm lane.

- 2026-11-02 — moved from FOREIGN to IMPORTGATE by `git mv` when FOREIGN merged into IMPORTGATE, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and FOREIGN had fallen far under it).

## Evidence added 2026-12-11 (ONEROUND orchestrator)

Two designers weighing the sphere loop's cusp question for ONEROUND
(`analysis/design-fork/a-sphere-loops-junction-that-turns-by-nearly-half-a-turn`,
`round-2/A.md` and `round-2/B.md`) both end at this row's move, and
add to it:

- **For a sphere the instrument import reads is the closed form, not
  only the walk.** `locate` takes its side from
  `geom_brep::props::curved::sphere_pole_left` (the stereographic
  turning sum, with `Cusp::Rounding` and a plane test held against
  rounding, looser than props' own premises), and falls to `walk_loop`
  through `Sides::left_holds` where that declines. STEP import is
  `sphere_pole_left`'s only consumer, so it, `PoleLeft`, `Cusp`,
  `require_turn_read`, `plane_side` and the sphere arm of
  `Sides::left_holds` go with this row.
- **Measured on the crate** (`origin/main` at `4b3825279a`; unit
  sphere, two section circles through one chord, poles 0.64 from the
  lens): the walk decides lenses 1e-2 and 1e-3 of the radius wide and
  straddles at 1e-4, with identical numbers at a band 400 times finer.
  Nothing in the walk's decision reads the band, so on a 0.25 mm sphere
  at ε = 1 µm it reads a 0.25 µm lens.
- **Not everything in "Owed" can retire.** Tier 3 still reads a spindle
  sheet's apex through `chart_singularity::holds`
  (`topo::validate`'s `sheet_unshown`: the sheet's door leaves a point
  on its axis unread), so `walk_loop`, `holds` and `Sides` stay for
  that caller until the sheet door reads its axis points; only the
  sphere arm goes.
- **Unchecked by either:** whether `Charted` or pcurve data blocks a
  body-free entry to the door, and whether a tied sub-band lens returns
  the door's "no path settles" (which tier 3 lists as exempt and import
  must refuse on).

ONEROUND's unit
`work/oneround/a-sphere-loops-cusp-and-a-pole-against-an-arc-are-decided-at-the-band.md`
(`oneround/sphere-cusp`, in flight) does the half that does not wait
for the door entry: props' premises at the band on re-posed
quantities, and `sphere_pole_left` refusing an in-band or Zero cusp
and an in-band pole where it falls to the walk today. After it the
function holds no rounding charge and reads nothing the band holds;
this row then deletes it.

## Evidence added 2026-12-12 (ONEROUND, `oneround/sphere-cusp`)

`sphere_pole_left` now reads on props' premises:

- the junctions' cusp premise reads `[topology.census]`'s number for the
  two arcs, from below (`geom_brep::span_gap_from_below`), beside a
  turn premise;
- a pole against an arc is read on its distance to the arc's circle.

An in-band or Zero cusp, or a pole in band of an arc, returns
`SideUnread::Banded` or the new `SideUnread::Cusp`. It is never handed to
the walk. Since PR 9032's review (its m1), a premise of the loop itself
in band (an arc's span, closure) returns `SideUnread::Banded` too; only a
loop that is not one of circle arcs on the sphere, or one refused past
the band (`PoleLeft::NoClosedForm`), still reaches `Sides::left_holds`'s
walk.

**Measured: a lens of two section circles through one chord.** Spheres of
0.25 mm, 1 cm, 1 m and 100 m, at the origin and 1 m from it; ε = 1e-6,
1e-9 and 1e-12; widths from 100·Kε down to 1e-4·Kε. Read through
`boundary_material_sign`, `locate` and `import_step` of the ball cut by
the two section planes:

- From 1.2·Kε up, all three read the lens (import has refusals of its own
  at 1.2·Kε, `props_sphere_loop_area`).
- Below Kε, every door refuses: props with `props_sphere_loop_cusp`;
  `locate` with `Side(Banded)` or `Side(Cusp)`; import with
  `SingularitySideUndecided` at normalization, or `props_sphere_loop_cusp`
  after it where the file's band is finer.
- Nothing reads a side from the walk.

On base, `locate` read sides of lenses down to 1e-4·Kε.

What `scan` and `holds` tell the user for a Zero cusp: "which side of a
face's boundary a sphere pole or cone apex lies on cannot be read: two of
the loop's edges leave a vertex along one direction within the
tolerance", ending in `LOOP_SIDE`'s lever ("widen the face where its
boundary passes it") and the tolerance that would read it.

This row deletes the function as before.

## Merged from `a-loop-the-chart-singularity-walk-cannot-certify-is-exempt` (2026-12-24, tracker clean-up)

**What the walk cannot certify**, so import refuses it `unreadable` (`geom_brep::chart_singularity::walk_loop`, `Unread::Loop`):

- a sample with no chart point, away from every singular point;
- a step the refinement cannot certify within its budget or depth: a curve near the axis that the speed bound reads as possibly turning round it;
- an edge with no speed bound, a rational spline;
- a loop that winds more than once (`crates/geom-brep/tests/chart_singularity_locate.rs`, `a_loop_winding_twice_and_an_unsettled_carrier_are_exempt`). No face of this kernel has one, and tier 1 or 2 should refuse it.

The doors' reading should take the first three. If the walk stays for any caller, its turn bound should follow the carrier locally.
