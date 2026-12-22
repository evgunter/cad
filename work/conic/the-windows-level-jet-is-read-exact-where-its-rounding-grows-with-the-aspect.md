---
id: the-windows-level-jet-is-read-exact-where-its-rounding-grows-with-the-aspect
kind: issue
title: The window's and the coplanar subdivision's level jet is read exact where its rounding as a length grows with the aspect, which the admission rule does not cover
status: closed
closed: 2026-12-13
opened: 2026-11-21
priority: P2
cost: M
branch: conic/level-jet
pr: 9141
---


Found by the review of PR 7221 (`oneround/rounded-pairs`, M4). The ruling
on it was to keep the jets exact, make the citation true, and schedule
the debt here.

## The site

`geom_brep::curve_pair::pose::Level::jet_at` reads `b`'s level along
`a`, `F = X²/A² + Y²/B² − 1`, and its first three derivatives locally at
a parameter. Two readers take that jet as exact (`Rounded::exact`):

- `pose::window`'s `local_taylor`, used by `Window::read`;
- `pose`'s coplanar subdivision, whose touch arm PR 6565 re-posed so
  that an exact jet places the touch (the `jet` closure beside
  `certified_subdivision_touching`'s caller).

The height's jet beside it is a short division-free chain, which the
admission rule (`geom_core::tolerance::admissible`) covers. The level's
jet is not. It divides by `A²` and `B²`, so it is dimensionless, and its
rounding read as a length (through `L·|F|`, `L` the larger semi-axis)
grows with `b`'s aspect `L/s`. The rule bounds a short chain on in-box
coordinates against the headroom; it says nothing about such a quotient.

## What was measured

Under PR 7221, with a running first-order bound on each read (the point
charged `DIRECTION_UNITS·u` at its reach, then the height's and the
level's chains), over geom-brep's 206 `curve_pair`/`pose` tests, about
133k window reads per ε at 1e-9 and 1e-12. The worst readings came from
`curve_pair::order_rows::the_needle_far_from_the_origin_reads_as_at_it`,
and were the same at both ε, to the last digit. The ratios are taken
against the band each read was decided at, so that test's reads used a
band that `CAD_TOLERANCE_EPS` does not move:

- the height's rounding reached 0.77 zero bands;
- the level's rounding times `L` reached 1.5 zero bands.

About 2.1k (1e-9) and 2.5k (1e-12) reads passed a tenth of a zero
band. They fell in the needle,
`conics_tangent_at_a_shared_end_read_one_answer_in_either_order` and
`thin_ellipses_tangent_at_a_vertex_meet_once_on_the_local_distance`,
plus `meet_reads_one_answer_in_either_order_over_random_near_parallel_pairs`
at 1e-9 and `the_leaning_rims_tangent_at_a_shared_end_meet_once_in_either_order`
at 1e-12. One fixture's worst case is not a bound.

## Whether a definite verdict is wrong

Not known. 1.5 zero bands is inside the 9 bands of headroom at K = 10,
so on the measured poses a definite reading past the escalation edge
keeps its sign. But the level's rounding grows with the aspect and with
the carriers' distance from the origin, while the band can shrink to
ε_min. So an admitted (ε, K) with a thin, far `b` (a small semi-minor
axis, its centre far from the origin) may put the loss past the
headroom. The window then reads a definite off, recedes or on from a
level that its rounding moves across the band. The coplanar subdivision
reads its clear and monotone tests the same way.

No probe has been built. Finding out needs that pose, read against an
exact oracle of the level (dyadic or `Interval`) at the finest admitted
ε. Hence P1 until someone measures it.

## Owed

Re-pose the level as a length: a distance form, or the level read as
`L·F` about the piece with its division taken by a pose decided first.
Then the admission rule covers it as it covers the height, under
`crates/geom-core/README.md`, "Float rounding" ("re-posing, never
charging"). Charging the jet instead was considered and ruled out for
PR 7221: it changes the arm PR 6565 re-posed for an exact jet. If the
probe shows no definite verdict can go wrong at any admitted (ε, K),
drop this row to P2.

P1 by `work/README.md` Priority: a possibly wrong definite verdict,
unmeasured.

## Parked on the curve-pair fix unit (2026-11-23)

`oneround/conic-pair-readers` (`an-arc-held-ellipses-readers-decide-apart-from-its-derived-centre`) is asked to re-pose the level from the stored point: the suspects lane showed the level's form `F = X²/A² + Y²/B² − 1` loses about u·a metres whatever its centre. This row is re-read against what that unit lands: what it asks may be met, or changed, by the re-posing.

## Moved to CONIC (2026-11-23)

Moved from ONEROUND by `git mv` when that track was split on Ev's answer to PR 7523 (`work/conic/log.md`); the id and the body above are unchanged.

**Un-parked (2026-12-01).** It waited on `an-arc-held-ellipses-readers-decide-apart-from-its-derived-centre` (PR 7543), which re-posed the readers of `curve_pair::pose` this row's sites live in; that unit has landed, so the sites are read on main as it now is before a fix is written.

## Measured (2026-12-13, `conic/level-jet`)

The probe the row asked for, on main as PR 7543 left it.

- **The jet against an exact oracle.** `Level::jet_at`'s chain at 23,327
  poses: `b` centred at the origin, at (700, −650) and at (999, 999); `L` 1,
  30 and 400; aspect `L/s` 1 to 1e6; held at its centre and on its arc; `a`
  a circle crossing `b` near either vertex. Exact rationals over the
  stored numbers, `a`'s point and derivatives taken as inputs. `F`'s
  rounding read through its gradient, `δF/|∇F|` (the distance it stands
  for), is at most 1.11·u·box at every pose, and at most 3.5·u·L (the
  suspects lane's u·a). The admission floor is 16·u·box. `L·δF`, the
  yardstick above, grows with the aspect to 4.5e5 zero bands at `EPS_MIN`
  and aspect 1e6. That is the factor `L/s` on a rounding of the
  coordinates' own order.
- **Why the readers hold.** `δF ≤ |∇F|·δ_Q + 3u`, `δ_Q` the in-plane
  coordinates' short-chain rounding, and `|∇F| ≥ 2/L`. A reader turns `F`
  into a length through the gradient (`level_clearance`, the window's
  local `D` bounds) or through `D ≤ L·|F|`. The second is loose by
  `L·|∇F|/2 ≥ 1`, the factor that scales its rounding, so to first order
  the computed bound falls short of `D` by at most `δ_Q`. The lower bound,
  ceiling `4/s`, moves by at most `δ_Q/2`.
- **Definite verdicts, end to end.** `curve_pair::meet` in both orders,
  with a circle at a vertex of a thin, far `b`, apart or crossing by a
  known gap of ±1.5 to ±1e3 Kε, at ε `EPS_MIN`, 1e-12 and 1e-9, K = 10.
  Coplanar: 13,824 reads, every one through `coplanar_ellipses`'s
  `Level`, none wrong. Tilted 0.3 and 1e-3 rad, so the window reads it:
  24,192 reads and 48,144 window levels, none wrong. A grid of 1,024 of
  them is the row `curve_pair::thin_far_rows` (990 answer).
- **Not shown.** That no admitted (ε, K) goes wrong. The one exposure
  named is a long piece's Taylor bound: `F″` carries a relative rounding
  of `δY/s`, which could cancel against a large `F(m)` at a clear
  decision. Neither sweep met it.

## Measured far (2026-12-13, `conic/level-jet`)

`b` with semi-axes `(L, L/3)`, `L` 1e2 to 1e9, its major vertex at
(123.4, −56.7, 0) in the box. It is held either at its far centre or on
its arc at that vertex, and read at the vertex and 50 m along the arc.

- **The jet**, against exact rationals over the stored numbers. Held on
  its arc, `δF/|∇F|` is at most 1.6e-14 m at every `L`, and 3e-15 m from
  `L` 1e4 up. Held at its centre it is 2·u·L: 2.3e-12 m at `L` 1e4
  (2.3 bands at 1e-12), 2.4e-10 m at 1e6, 2.7e-7 m at 1e9. That is the
  `−1` of the centre form.
- **Definite verdicts.** `meet` in both orders against a circle (radius
  1 or 30) set at the arc point, coplanar or tilted 0.3 rad, ±3 to
  ±1e3 Kε off. Truth is the exact level along the circle's evaluated
  points. A placement from `b`'s own evaluated point is not truth: held
  at a centre 1e9 off, that point stands 2e-8 m off the stored curve.
  - Arc-held: 576 reads at ε `EPS_MIN` and 1e-12, all right, none refused.
  - Centre-held: 2 wrong, at `L` 1e6, ε `EPS_MIN`, 50 m along the arc.
    The circle, radius 30 and coplanar, crosses the stored curve 9.4e-12 m
    deep (4.8 Kε) and `meet` reads no meeting in both orders, through
    `coplanar_ellipses`'s `Level`, whose rounding there is 2.4e-10 m.
    Every other far centre-held read is right or refused.
  - Such a carrier is past the edge certificate's size limit at that ε,
    so no built body holds it. The curve-level door `curve_pair::meet`
    answers it.

## Measured within the admitted size, and the ruling (2026-12-13)

The far grid was run again with `L` at each ε's admitted size,
`ε/(6·10⁻¹⁶)`: 329 m at `EPS_MIN`, 1,667 m at 1e-12, 1.67e6 m at 1e-9.
It was also run at 1e4 to 1e6 m at 1e-9, and one decade past each limit.
Truth is the exact level along the circle.

- Held at its centre, the jet's rounding as a distance is 2·u·L at
  most: 0.55 ε at `EPS_MIN`'s limit and 0.4 ε at the other two. One
  decade past, it is 4 to 5 ε.
- Through `meet`: 2,112 reads joined to the exact truth, at every
  size, held at its centre and on its arc, with 0 wrong. Past the limit,
  28 crossings refused at the centre-held ellipse, and every other read
  was right.
- The two wrong verdicts in "Measured far" above are at `L` 1e6 at
  `EPS_MIN`, three thousand times past that ε's admitted size, through
  `curve_pair::meet`, which reads no size limit.

So, on the CONIC orchestrator's ruling, the level stays `F`, and its
two sites (`pose::Level`'s docs, `window::local_taylor`) state what
holds.

**What holds, as the review of PR 9141 measured it** against a
double-double truth of the stored numbers (40,000 points a pose).
`|F̂ − F|/|∇F|` is:
- held at its centre: 2.7 to 3.2 u·L, the `−1` of its centre form;
- held on its arc, read away from its anchor: up to 5.8 u·L;
- held on its arc, read beside its anchor: the coordinates' own, 0.2 u·L
  at `L` = `R`.

This corrects the `2·u·L` above and an earlier `1.5u·L` claim. Within
the run's rounding reach `R` (`Tolerance::rounding_reach`: 998 m at
`EPS_MIN`, 5,067 m at 1e-12, 5.07e6 m at 1e-9), `5.8u·R` is
`0.36(K − 1)ε`, inside the headroom at any K. `D ≤ L·|F|` is loose by
`L·|∇F|/2`, the factor that scales its rounding.
`curve_pair::pose::level_rows` holds the three bounds with a quarter's
margin. The admitted size read above as `ε/(6·10⁻¹⁶)` is a hand copy
with no source constant; the rows read `R` instead, and pass at
`L` = `R`.

The row drops to P2 on what it still holds:

- **The residue.** `F″` carries a relative rounding of `δ/s`, `δ` the
  in-plane coordinates' rounding, and a long piece's Taylor bound could
  cancel it against a large `F(m)` at a clear decision. Neither sweep met
  it, in-box or far.
- **The door past the size limit.** `curve_pair::meet` answers a
  centre-held ellipse far past `R`, where the level's rounding reaches
  the band. No built body holds such a carrier: the edge certificate
  refuses it. The door's refusal is
  `a-curve-pair-reads-a-centre-held-far-conic-definitely-past-what-its-placement-fixes`.

`curve_pair::thin_far_rows` holds both grids: the thin one (1,024 reads,
990 answering, pinned) and the far one up to `R` (512 reads, all
answering, pinned).
