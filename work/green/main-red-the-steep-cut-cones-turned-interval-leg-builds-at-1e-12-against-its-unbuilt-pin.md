---
id: main-red-the-steep-cut-cones-turned-interval-leg-builds-at-1e-12-against-its-unbuilt-pin
kind: issue
title: Main red at ε = 1e-12: a_cone_below_a_steep_cut_is_embedded_by_its_line_corner_alone pins its turned Interval leg unbuilt, and it builds
status: closed
opened: 2026-12-06
priority: P1
cost: C
closed: 2026-12-09
---


## Finding

From EMBED's lane `embed/one-unread-corner` (PR 8404, 2026-12-06),
attributing the sweep file's reds at ε 1e-12 for its review.

`self_intersection_proves_injectivity::a_cone_below_a_steep_cut_is_embedded_by_its_line_corner_alone`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`) holds its
`Interval` legs finer than 1e-11 to what they read at 1e-12 (`Fine`):
"as built and far out refused `Departure`, turned and mirrored not
built". At ε 1e-12 it panics at line 10693:

```
((1.0, 0.0, 1.0), (0.75, 0.7, 4.24), false), Turned at Interval is pinned unbuilt and builds: pin what it reads
```

The same message on main `b203ee3391` (the PR's merge base) and on the
PR's head `43f7e68d38`, run alone at ε 1e-12; PR 8404 changes nothing
the row reads (its counters: 0 posed answers changed over 31,348 asks).
No row on any slate named this test.

## What is needed

Read what the turned `Interval` leg now reads at 1e-12 and pin that
(the message asks for it), after finding which merge made it build:
`work/pcert/an-interval-base-cut-of-a-cone-does-not-build-at-1e-12.md`
is the nearest open row (the base cut's own build at 1e-12), and may
share the cause.

## Closed (2026-12-09)

Re-pinned to what main reads (test only). At ε 1e-12 the `Interval`
leg turned now builds, and reads what the legs as built and far out
read: `Uncertified Departure other x plane across an edge`, now pinned
as that whole class. The probe counted three faces, as the `f64` body
has. The mirrored leg is still unbuilt (its
image's rows refuse the pcurve `Envelope` at a margin of `1.81e-12`).
Measured on main `345203dda5` by a diagnostic probe of all four legs
(48257689222; scratch ref `green/cone-rim-probe2`). The row now pins
`[Departure, Departure, Departure, Unbuilt]`.

**The causing merge: PR 7609** (`onehome/skin-turn`, merged
`b7db460e6c`, 2026-12-04). It squares an `Interval` rigid motion's
frame by its centered form, narrower than the plain Gram–Schmidt, so
the turned image's finish certifies where it escalated before. Hosted
probes of the row at 1e-12 (each a scratch ref with main's `probe.yml`)
read the old pin green at `c0481a7a44` (the pin's own merge,
48270648647), `fb2f54312e`, `20ff3f9f58`, `fc60aa7171`, `a22c1d7a8a`,
`1f01465785` and `241a8aecdc` (48275723394, the merge before 7609), and
red at `1c22b9c7ec` (48273558465; its only crate change after
`241a8aecdc` is 7609's), `42503ec5c2`, `21b8d82c7b`, `1f16e4f7a6` and
`81bc13f281`.

**Why the new reading is right.** A leg that builds where it was
unbuilt is a gain, and its verdict is a refusal, which is no wrong
answer; PR 7609 holds its frame to every point of the box it squares
(`rigid_motion::tests::a_bracket_frames_squaring_holds_every_point_of_its_box`).
The cone cuts' other unbuilt `Interval` legs stay on PCERT's
`work/pcert/an-interval-base-cut-of-a-cone-does-not-build-at-1e-12.md`,
where this evidence is added. The two rows did not share a cause.

The PR gate never ran this row at 1e-12: it is in the slow set, and the
gate's 1e-6/1e-12 rows run the `ci` profile's default filter, so the
PASS lines PRs 8044, 8138, 8153, 8328 and 8747 show for it are at the
default ε.
