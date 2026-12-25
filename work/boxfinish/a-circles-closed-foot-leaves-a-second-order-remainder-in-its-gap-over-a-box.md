---
id: a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box
kind: issue
title: A circle's closed foot goes through atan2 and back, so over a box a point on the circle reads its gap a second-order remainder off zero
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: boxfinish/the-sine-and-cosine-of-an-arcsine
refs: [a-point-at-twice-an-arcsine-reads-off-its-plane-by-the-square-of-the-box, a-closed-foots-zero-reach-enters-its-gap-as-an-unknown]
---


Measured at `Sym<Interval>`, ε 1e-9, a box of half-width 1e-4, with the
closed foot's gap read alone (`Foot::gap_reading`,
`crates/geom/src/curves/on_carrier.rs`). A point on a circle of radius
0.5, which every member puts on it, escalates on `curve_carrier_gap`:

| case | gap reads |
|---|---|
| the radius boxed, the point at angle 0.7 | `[0, 2.6e-7]` |
| the circle fixed, the point rolling about angle 0.7 | `[0, 3.0e-8]` |
| the circle fixed, the point `(x, √(r² − x²))`, `x` boxed about 0 | `[0, 2.0e-8]` |

A point at angle 0, and a circle moved with its point, read on. The
foot's angle is an `atan2` and its point a `cos` and a `sin` of it, whose
composition the forms do not reduce, so the gap is not the zero form and
the first-order read leaves its remainder.

`Curve3::clearance`, the same distance in closed form, proves zero in the
last two cases. It does not where the radius is boxed: it reads
`[0, 4.0e-8]` there.

No document measured on that day needs it (one since does, below): the pin, the placed copies and
`kitchen_sink` read every gap once the closed foot carries no bound.

## A document needs it (2026-12-24)

A disc standing on another of its radius and turned about their axis refuses on
this gap at every box tried from ±1e-4 up
(`work/boxfinish/a-disc-turned-on-another-of-its-radius-is-refused-or-left-open-over-any-turn`,
which has the numbers and the callers). `Curve3::clearance` for the gap is not
enough there: a vertex that splits the rim is then held against the circle at the
split's angle (`EndpointEnd`), the same `cos` and `sin` of an `atan2`, with the
same remainder. So what is owed is that composition itself: `cos(atan2(y, x))` is
`x/√(x² + y²)` and `sin` of it `y/√(x² + y²)`, wherever the direction has a
length. Inferred, not built. The angle also carries whole and half turns
(`stable_azimuth_as` adds `π`, `Period::near` a multiple of `τ`), which a rule
would have to see through.

## The rule tried, 2026-12-24

A prototype beside rule D: `cos(±atan2(Y, X)) = X/√(X² + Y²)` and `sin` likewise.
Rule H already splits off the added `π` and whole turns.

**It needs a premise at the origin.** Over a box the numeric channel refuses
first: `interval-transcendentals`' `atan2` answers a box that holds the origin
`Trv`, and nothing uncertified is asked for an identity. At a point nothing
refuses, since `atan2(0, 0)` is 0. At `Sym<f64>`, with `λ` a parameter at 0 and
`b = 1e-4`, `cos(atan2(λ²b, λ²)) − 1/√(1 + b²)` is 5e-9, and the bare rule proves it
zero. `Sym<f64>` is the scalar of the coincidence door. The premise that
`X² + Y²`, reduced, is manifestly positive (`manifest::positive`) reads no value,
declines that case, and changed no outcome on any document below.

**What it cures and what is left.** For the disc at 0.7 rad, containment and
`EndpointEnd` both pass at ±1e-4, ±1e-3 and ±1e-2, and it still certifies at no
width tried. What refuses next is below. For a rim in quarters at 0.3 rad
`EndpointEnd` itself still reads the box squared, `[0, 1.0e-6]` at ±1e-3. Why the
fold does not reach that one was not read.

**What it costs.** `kitchen_sink`, `heat_sink` and `die_composed`, the first two
variables each boxed alone at ±1e-3: the same nodes, verdicts and signs, and times
within a tenth. `geom-core`'s fast set passes but for two rows that hold that an
`atan2` never folds; 297 `m10_*` and symbolic rows of `editor-core` pass.

**The prototype** is commit `e103d440241`, reverted by the one after it, so it is in the
history and in no build.

**Where it would act** (call sites sorted by reading, not each opened). About 17
store the angle as an edge's parameter: in `boolean/fate.rs`, `overlap.rs`,
`reduce.rs`'s split, `replace_face.rs`, `shell.rs`, `offset_axial.rs`,
`offset_derive.rs`, `splitting/section.rs` and `sweep`'s `blend/surgery.rs`. Tier 3
certifies such an edge again from its stored angle (`EndpointEnd`), so a point kept
beside the angle does not remove the comparison: these need the rule. About 7
are feet (`curves/on_carrier.rs`, `curve_pair/on_surface.rs`, `edge_wedge.rs`,
`curve_pair/walk.rs`, `spiric_plane.rs`), which could take the point straight from
the direction. The rest are chart phases and the crests and roots of harmonics.

**What it owes before it lands**: the premise, `Form`'s lowest-terms argument with
`√(X² + Y²)` as a fifth source of denominators, and the two rows that say no
`atan2` folds (`rule_d_folds_nothing_at_any_other_argument`,
`r2_rule_d_folds_nothing_past_its_caps_or_at_other_shapes`).

**The re-chart no longer stands in front of it** (2026-12-24): `work/topo/a-re-chart-keeps-a-restated-edges-rows-by-same-value-so-the-symbolic-scalar-drops-them`
is closed, and the disc holds the `f64` record over ±1e-6 without this rule. The rule
still finishes no document by itself, nor with the two cures of the table below beside it.

**What refuses once the rule is on** (2026-12-24). Discs of height 1 on one of
radius 1, one variable boxed, union and intersection at ±1e-4, ±1e-3 and ±1e-2:

| pose | rule alone, main `265e7a7d604` | and one witness for a shared run (PR 10757) | and the window's clip (`work/boxfinish/a-window-held-to-a-span-answers-the-hull-of-its-two-ends-over-a-box`) |
|---|---|---|---|
| stacked halves, 0.7 rad | `MeetRead::Same`, two rims' meetings, `[0, 3.0e-6]` at ±1e-3 | `RuledRegionRead::Component`, a ray walk no path of which answers | the intersection builds with 666 to 680 readings open; the union is refused at its finish, `ChartLoopRead::LoopWhole` |
| stacked halves, 1.9 rad | `SpanRead::EndChord`, the same place, `[0, 1.8e-6]` at ±1e-3 | the same | the same two |
| stacked quarters, 0.3 rad | `EndpointEnd`, as above | not run to its end | refused with no walk asked |
| overlapping halves turned | `CurvedPierceUnsupported`, as on main at ±1e-6: a limit, not a margin | not run to its end | refused with no walk asked |
| half off centre, slid | this row's gap still, which the rule does not fold there; not traced | not run to its end | refused with no walk asked |

What is left of the stacked halves' union is
`work/boxfinish/a-rims-sweep-is-read-back-against-its-ends-so-over-a-box-its-whole-turn-stays-open`.
Without the rule no leaf
is lost there: main `cc38bd4eac3`, 77 runs over ten poses or parts of them, 30 of
which refuse on this row's gap.

**Which readings the intersection leaves open** (measured 2026-12-25, the two
stacked halves' intersections, the rule on, the spin boxed; the scratch tree
stands on a main of 2026-12-24, and the rule is in no build). At `f64` none is
open, of 10,689 and 10,694 decisions. Over a box both poses leave 666 open at
±1e-4 and 680 at ±1e-3 and ±1e-2, of about 11,600:

| reading | open |
|---|---|
| `WindowRead::Gap` | 400 |
| `EndRunRead::Off` | 96 |
| `SpanRead::EndChord` | 96 |
| `RuledRegionRead::At` | 32 |
| `WallRead::WindowAtEnd` | 24 |
| `EdgeFacePose::Noise` | 16 |
| `SeparatingRead::Gap` | 2 at ±1e-4, 16 at the wider two |

The first on the log is `SeparatingRead::Gap` at 0.7 rad, `[-1.5e-7, 1.1e-8]` at
±1e-4, and `SpanRead::EndChord` at 1.9 rad, `[0, 6.2e-7]`; then `EndRunRead::Off`
and `EndChord` by turns in both. Those first few grow with the square of the
width, a hundredfold for ten. None was traced to its cause.

## The distance is read too (2026-12-25, `honeone/circle-distance`)

`Curve3::on_carrier` now decides On off `Curve3::clearance` where the foot's gap is an undecided enclosure that reaches the zero and the foot is the nearest point. The table's last two cases read on through it (a point rolling by its angle, and by its root, about a circle of radius 0.5, ±1e-4 and ±1e-2). The first does not: with the radius boxed and the point at angle 0.7, both are undecided. The composition above, and `EndpointEnd`'s reading, are as they were.

## The rule held against plain pairs of primitives (BOXFINISH, 2026-12-25)

The prototype (`e103d440241`) on main `dd5bc9d18e`, drives of one leaf at `Sym<Interval>`: the first
stopper is the same reading in nine poses over ±1e-3 and in five over ±1e-6, and none certifies. What it
changes is one margin. A ball of radius 1 and a square tube (0.4 outside, 0.2 inside) along x, 0.3 off the
plane of the ball's seam, that distance boxed, stops on `SectionSiteRead::SiteFootAlong`: `[0, 1.07e-5]`
over ±1e-3, 1.06e-7 over ±1e-4 and 1.06e-9 over ±1e-5, and 5.1e-6 over ±1e-3 with the rule. Its form has
`sin` and `cos` of an `atan2` under a magnitude. With the bore boxed it is `[0, 8.0e-6]` over ±1e-3, and
the subtraction certifies over ±1e-6.
What stops most of those poses is `work/boxfinish/a-point-at-twice-an-arcsine-reads-off-its-plane-by-the-square-of-the-box.md`.

Moved here from `work/conic`, which has no orchestrator, to be built with
`work/boxfinish/a-point-at-twice-an-arcsine-reads-off-its-plane-by-the-square-of-the-box.md` as one unit (2026-12-25).

## The premise written, not read (2026-12-25)

Where `stable_azimuth_as` decides which side of its cut a direction lies on, the direction has a length, and the
angle is written `atan2(Y/ρ, X/ρ)`, `ρ = √(X² + Y²)`, its number still `atan2(Y, X)`. The square of that direction is 1
by its form. A prototype of it with the arcsine's closed form, on main `dd5bc9d18e`, drives of one leaf, discs of
height 1 on one of radius 1, each rim two halves, the spin boxed at ±1e-4:

| pose | main | with the prototype |
|---|---|---|
| 0.7 rad, ∩ | refused on `EndpointEnd`, `[0, 1.2e-7]` | builds, 20 open: `EdgeFacePose::Noise` 16, `SeparatingRead::Apart` 4 |
| 0.7 rad, ∪ | the same | refused at its finish, `ChartLoopRead::LoopWhole`, `[0, 3.0e-7]` |
| 1.9 rad, ∪ | not run | the same, `[0, 1.9e-7]` |

`LoopWhole` is `work/boxfinish/a-rims-sweep-is-read-back-against-its-ends-so-over-a-box-its-whole-turn-stays-open.md`.
