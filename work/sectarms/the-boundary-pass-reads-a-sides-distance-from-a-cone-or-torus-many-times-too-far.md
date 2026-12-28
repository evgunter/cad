---
id: the-boundary-pass-reads-a-sides-distance-from-a-cone-or-torus-many-times-too-far
kind: issue
title: A section leaves out a wall's side within ε of a cone or torus, whose distance the boundary pass reads 2 to 14 times too long
status: open
opened: 2026-12-23
priority: P2
---


Found fixing the same reading for limb 3 (#10054, 2026-12-23).

## What happens

`read_section` (`crates/geom-brep/src/ssi/section.rs`) decides whether a
wall's side lies on its partner (`ssi_boundary_on_partner`) by
`Pieces::metres`. For a partner read by its form, that divides `|φ|` by a
bound taken over the whole side's control box in the partner's frame. A
quarter rim's box reaches the partner's axis, where the bound is weakest.

Measured on limb 3's use of the same arithmetic, on the quarter rims of
`crates/geom-brep/src/pair_section/spline_implicit/rim_rows.rs`: 2.000 times
the true distance on the cone, 13.98 on a torus of minor radius 0.1 m.

So a side 0.6 ε off a cone reads 1.2 ε and is not taken as on it. The bound
is an upper one, so no side past ε is taken as on the partner.

## The wrong answers

`pair_section` at ε 1e-9 on 831adfd232 (#10054), whose diff does not touch
this reading; the base was not run. The wall's row `v = 0` stands off the
partner by a uniform `k ε` along `rim_rows.rs`'s quarter rim. The arched
wall also crosses the partner higher up; the leaning one only leaves it, at
slope 0.2.

| wall | k | plane, cylinder, sphere | cone | torus |
|---|---|---|---|---|
| arched | +0.3 | the crossing arc and the row | the same | the arc alone |
| arched | +0.9 | the crossing arc and the row | the arc alone | refuses |
| leaning | −0.9 | escalates | an arc between the two end sides | refuses |

"The arc alone" leaves out a contact within ε along the whole row, and
nothing refuses. A side that reads past ε goes to "in band" or to the root
search, which finds no root on it, so the pass reports nothing there. The
guard that asks the sides themselves (`sides::past_the_band`) runs only
where the section has no component, and here it has one.

The torus also refuses poses the others answer (`ssi_boundary_crossing`).

## Measured again on main 20bdca1c89

At ε 1e-9, 1e-6 and 1e-12, which answer alike. The section lists the arc and
leaves out the row that lies within ε, with no refusal, where the wall is:

| wall | cone | torus |
|---|---|---|
| arched | ±0.6, ±0.9 ε | +0.3, ±0.6 ε |
| leaning | −0.6, −0.9 ε | −0.3, −0.6 ε |

At −0.6 and −0.9 ε (and −0.3 on the leaning wall) the right answer is a
refusal: the wall crosses the partner in band of the row, and #10279 says so.
At the positive poses it is the arc and the row. Nothing was seen invented, or
on the wrong side.

The other way, main refuses where the row can be read: the leaning wall at
+0.6 and +0.9 ε off the cone and +0.3 to +0.9 ε off the torus, and every pose
0.9 ε or more off the torus (`Pinched`, `ssi_boundary_crossing`).

`today_a_row_within_eps_of_a_cone_or_a_torus_is_left_out_beside_the_arc`
(`crates/geom-brep/src/pair_section/spline_implicit/rim_off_rows.rs`) pins
three of these as what the section does today, not as right. Whoever cures
this turns it round.

## On finished bodies

A round loft, its rim of radius 0.225 m standing `k` ε off a ring torus or a
cone, through both unions, both intersections and both differences, on the
same main. On the solids' own faces, at ε 1e-9 and the wall arched, the
section leaves the rim out on the torus at +0.4 ε and past it, and at −0.5 ε
and past it, and on the cone at +0.7 and ±0.9 ε. It reads the rim on the torus
at −0.45 ε and nearer, and on the cone at ±0.6 ε and nearer.

| pose | what the six ops do |
|---|---|
| torus, arched, +0.4 ε | all build, right |
| torus, arched, −0.5 ε | three build, right (loft ∪ torus, loft ∩ torus, loft ∖ torus); three refuse |
| torus, arched, +0.45, +0.5, ±0.9, −0.6 and −0.7 ε | all refuse |
| cone, arched, −0.6 ε | three build, right; three refuse |
| cone, arched, +0.55 to +0.9 and −0.9 ε | all refuse |
| cone and torus, leaning, ±0.3 to ±0.9 ε | all refuse |

"Right" is a volume within its half-width of an independent integral, and
tier 3. Moving the rim by ε changes the volume by about 1e-10 m³, so this does
not see which side of ε the rim was put on. **No wrong body is known.**

## A cure was built, and closed

PR 10279 (closed, not merged; its branch `sectarms/rim-row-distance` keeps the
code and its rows) reads the distance at the foot. Each curved form factors as
`x(2y ± x)`, `y` a polynomial of the curve's point, so the distance follows
from `f/y` and `y` in closed form, and no radial reach is bounded over a box.
It reads every pose above as the plane is read.

Against that main it gained no solid and lost some. Of 33 poses within ε tried
at ε 1e-9, 22 arched and 11 leaning, none has an op that builds there and
refuses on main; at −0.5 ε off the torus the three ops above refuse, at 1e-6
and 1e-12 too.

**Why −0.5 ε is lost.** The section then refuses with a margin of 1.043 ε.
Read, not tried: once the rim is seen on the torus, the arc in which the
arched wall crosses it, 1.03 to 1.04 ε along the wall from the rim, is in band
of it. Main builds the right body there because it never reads the rim.

**What it costs.** The six ops at +0.35 ε off the torus took 1.33 and 1.37
times main's time, in two passes, with the strip change below: once the rim is
read, the strips beside it are.

**The strip change** (PR 10570, closed; branch
`sectarms/a-strip-is-cut-no-finer-than-it-needs`) stops cutting a strip into
pieces once no cut can change its answer. It stands on main by itself and is
free to take up alone. There it spends 180 partial readings against 2,700 on a
flat wall at 30° to a plane, its side 0.9 ε off, and gains no solid: six ops at
ε 1e-9, main against it, two passes: a torus 404, 328 against 399, 346 s; a
cylinder 97, 93 against 103, 97; a sphere 289, 274 against 291, 284; a cone
221, 209 against 230, 220. On PR 10279's branch one section 0.9 ε off a torus
went from 51 s to 2.0 s with it.

## What a cure has to do

Read the rim within ε of a cone or torus as on it, and then either still
answer where the wall's other crossing stands just past ε of the rim, or
refuse there on purpose and say that the three ops are given up.

## 2026-12-26: no body wrong, so P2

Measured on main `d6e51437fa5`, nothing built. The sections answer as in the
table above, at ε 1e-9, 1e-6 and 1.37e-12 wherever they were compared.

**One more pose is left out in silence:** a lofted prism's straight edge along
a cone's generator, at ±0.9 ε, on the solids' own faces.

**Bodies.** A quarter-sector loft, its arched or leaning wall's rim `k` ε off a
cone or a torus, through both unions, both intersections and both differences:
26 poses from ±0.4 to ±3 ε at 1e-9, eight of them again at 1e-6 and 1.37e-12.
Every op refuses. No wrong body is known.

**A smaller cure, tried and taken out again.** The bound that `Pieces::metres`
divides by, taken over each of 64 stretches of the side (`metres_over`) and not
over its whole net. At 1e-9 the cone's grid is then the plane's, and so is the
torus's but for `Pinched` at ±9.9 ε. In the eight body poses run with it no op
builds. What stops them:

| pose, ε 1e-9 | with the rim read | main |
|---|---|---|
| torus, arched, +0.4 and +0.6 ε | the row's carry, `Carry(SideRow(CertificateEscalated { limb: Tube }))` | the same, and at 0 |
| torus, arched, +0.9 ε | the same carry | the join, `DescriptionUncertified` |
| cone, arched, +0.4 and +0.6 ε | `EdgeCarrierUnsupported` at `RingRun` | the same, and at 0 |
| cone, arched, +0.9 ε | the join, `DescriptionUncertified` | the same |
| torus, arched, −0.4 and −0.6 ε | the section | the same |

So the next readers do not take a rim on a cone or torus even at 0, and
reading more rims as rows gains nothing before they do. The three ops that PR
10279 lost at −0.5 ε are lost in the section itself: the arc stands 1.03 to
1.04 ε from the rim, in band of it, and a wall off a plane escalates in the
same way at −0.6 ε. That fixture was not run again.

**No code until a reader past the section gains by it.** Then the stretches
above are the cheap form of the cure.
