---
id: a-pole-read-in-an-arcs-plane-but-off-its-span-takes-circulation-plus-one-by-fall-through
kind: issue
title: a pole near an arc's circle is read on the arc or given circulation +1, and props accepts an inside-out sphere face
status: closed
opened: 2026-12-11
priority: P1
cost: E
parent: site-rounding-charges-owed-a-re-posing
closed: 2026-12-15
pr: 9018
---


Reported by a designer weighing the sphere loop's cusp question
(2026-12-11), from a Python replica of the formulas. **Not verified in
the tree**: nobody has run it.

`geom_brep::props::curved::pole_against_arc` decides
`props_sphere_pole_plane` on the pole's height over the arc's carrier
plane, in metres. On a small circle that height is the pole's distance
to the circle times ρ/R (ρ the circle's radius, R the sphere's), so a
band on it reads "in the plane" a pole many bands clear of the circle.
When it reads Zero and the pole is decided off the arc's span,
`circulation(arc, Sign::Zero)` returns +1 by fall-through.

The replica: a unit sphere, a circle of radius 0.01, the pole 5e-5
inside the cap (height +5.0e-7, Zero at the band (1e-6, 1e-5)), the arc
the whole circle less a gap of half-width 2e-5 about the pole's foot.
The true image sweep is −4.76; the formula with circulation +1 gives
+7.80, which is 4π off. A loop holding such an arc (a keyhole or a
notched small circle near a pole) would read the wrong side; since the
reading is cross-checked against the sense bit, the likely symptom is a
false refusal of a valid face.

Not checked by the reporter: that `arc_point_margin` decides Negative at
that gap, and `classify_as`'s Zero arm.

**To do first:** build the body and run it. The re-posing both designers
of that question name for the neighbouring reader (the pole's signed
distance to the arc's circle, decided at the band) is the same meter
this site needs; the unit that question becomes takes this row if the
run confirms it. Shared ground: `props/curved.rs` is NEARPOINT's and
SPIRICARM's by `work.py territory`.

## Reproduced on main, 2026-12-11 (the `oneround/sphere-cusp` lane's report)

On base `0b4ea1f7`: `props_sphere_pole_arc::a_pole_a_few_bands_inside_a_notched_small_circle_reads_its_side`
(`crates/geom-brep/tests/props_sphere_pole_arc.rs`, on
`oneround/sphere-cusp-wip` at `72b9db5e`). Unit sphere, a small circle
of angular radius 0.01, the north pole 50ε inside the cap, a gap of
half-width 20ε (scaled to the run's ε). The truth is north left, south
right, so the loop encodes no side; the base reads
`boundary_material_sign = Ok(Encoded(Positive))`, the cap claimed
pole-free, and the complement's sense bit is falsely refused. The same
fixture with the pole 2e-3 inside (plane height definite) reads
`Unencoded`, which isolates `circulation(arc, Sign::Zero) = +1` as the
cause. Banded P1: a valid body is refused. Whether the same fall-through
can accept a wrong bit is asked of the lane. The unit fixes it by the
Zero arm leaving the circulation unread.

## The mechanism corrected, and a wrong bit accepted (2026-12-11, the lane's four rows)

`crates/geom-brep/tests/props_sphere_pole_arc.rs` on
`oneround/sphere-cusp-wip` at `38806928`, base `0b4ea1f7`, default ε;
fixtures `notched_cap` and `keyhole` (unit sphere, a small circle of
angular radius 0.01, gap half-width 20ε, inset ±50ε). Each row's truth
is fixed by construction, and the same row with the offset at a
definite 2e-3 reads it on base.

Two mechanisms, not one:

- **A pole inside the circle is read ON the arc.** `pole_against_arc`
  asks `arc_point_margin` (the span test `⟨P, M⟩ − cos(dt/2)`) of a
  point off the circle, where the test is exact only on it; for a span
  over half a turn a point inside the circle reads in span, so the pole
  is taken as on the arc and left unread. The first reproduction above
  is this, not the fall-through.
- **The fall-through** (`circulation(arc, Sign::Zero) = +1`) fires for a
  pole outside a reversed arc, nearer the circle than about 1/√2 of its
  distance to the arc's ends.

| row | truth | base |
|---|---|---|
| inside, forward, notch closed by a chord | `Unencoded`, both bits measure | `Encoded(Positive)`: the right bit refused |
| inside, forward, keyhole through the south pole | `Encoded(Negative)` | `Unencoded`, both bits measure: **the inside-out bit accepted** |
| outside, reversed, chord | `Encoded(Negative)` | `Unencoded`: **the inside-out bit accepted** |
| outside, reversed, keyhole | `Encoded(Negative)` | `Encoded(Positive)`, the opposite side; `curved_face` refuses both bits through a second premise, tier 3's check 6 reads the same encoding |

Banded P0: a wrong answer on main. The lane reads that tier 3's
chart-singularity check (the doors) still refuses the inside-out body
of rows 2 and 3 for holding the pole off its vertices; it is asked to
show which doors accept the wrong bit end to end. Both mechanisms are
fixed by one meter, the pole's signed distance to the arc's circle,
which the lane may land first as its own PR (`oneround/pole-meter`).

## Corrected by the lane, 2026-12-11 21:52Z: row 4 was not a simple loop, and no wrong encoded side is known

The lane's fourth fixture crossed itself (the meridians to the south
pole crossed the cap); rebuilt with detours through the equator it
reads correctly on base, and the lane argues the fall-through's error
is always +4π in the turning, so it flips a side only for a pole truly
left of the loop. What stands on base, the lane's claims, all three
green on its head at ε 1e-6, 1e-9 and 1e-12:

- **Row 1** (inside, chord): `Encoded(Positive)` where the loop encodes
  no side. End to end, tier 3's check 6
  (`boundary_material_sign_holding`) pushes `CurvedSenseInverted` for a
  face whose sense bit is right: a valid body refused.
- **Rows 2 and 3**: `Unencoded` where the truth is `Encoded(Negative)`.
  Check 6 passes the inside-out bit and `curved_face` measures it. The
  inside-out face holds a pole in its interior off any vertex, so tier
  3's chart-singularity arm refuses that body as a whole: the wrong bit
  is accepted by the props readers on a construction-state face, not by
  validation. This is read from the code; no body was built through
  `validate`.

Re-banded P1 on that: the wrong reading reaches a props reader of a
face validation refuses, and a valid body is refused by a wrong
premise; neither is a wrong answer about a valid body. The lane lands
the meter first as its own PR (`oneround/pole-meter`) and is asked to
run rows 1 to 3 through `validate` once, so the end-to-end statements
are measured.

## Closed

Fixed by PR 9018 (`oneround/pole-meter`, merged 2026-12-15 as
`a36cd9a43c`): a pole against an arc is read on its distance to the
arc's circle, the span test reads the pole's foot, and `circulation`
takes a `NonzeroSign`, so the Zero fall-through no longer exists. Its
rows are `crates/geom-brep/tests/props_sphere_pole_arc.rs`. The row
rode with the sphere-cusp unit (PR 9032) but was carried by 9018, which
landed first; it was closed late, on 2026-12-19, when lint caught it
riding a closed carrier.
