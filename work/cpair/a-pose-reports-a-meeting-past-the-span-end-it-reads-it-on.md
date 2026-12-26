---
id: a-pose-reports-a-meeting-past-the-span-end-it-reads-it-on
kind: issue
title: A meeting read on an arc's end is reported at the carriers' root past that end, a different point in each order and up to 1.31 zeros off a span
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found in the review of the fix of
`two-meetings-the-ends-find-at-one-root-are-taken-for-both-roots`, in 4 of 40,000
draws, on main as on that fix. In those four no meeting is missed or invented, and
both orders list the same number. **A later search found one invented**, below.

## What is so, measured

A line and an ellipse's or a circle's arc in one plane. An end of the arc stands
`1.03`, `1.07` and `1.21 ε` off the line in three of the draws, in the band's gap,
so it is held and no meeting. The carriers' root lies `0.94`, `0.59` and `0.86 ε`
past that end. The root is read on both spans, on the arc AT its end
(`Hit::End`), and rings the held end away.

The point that is reported is not the arc's end and not on the arc:

| first span | the point is | off the arc | off the line |
|---|---|---|---|
| the arc | the arc's carrier at the root | `0.94`, `0.59`, `0.86 ε` | `0.48`, `0.98`, `0.99 ε` |
| the line | the line at the root's foot | `1.06`, `1.14`, `1.31 ε` | `0` |

So a meeting that says `End(Start)` can name a point that is not that end, that
is another point in the other order, and that is more than the zero from a span
it is read on.

## A meeting where the spans have none, measured

By the same road: a root past one span's end by less than the zero, and within
the zero of the other curve. Each distance is read alone and passes, though the
spans themselves stand further apart than the zero. C5 has such a stretch
escalate, and `meet` answers `Ok` with a meeting. In 6 of 180,000 draws at `f64`
(ε 1e-6 and 1e-9, on main at `654356c498`), and in none of 20,000 at `Interval`.
In five the spans' least distance is 1.03 to 1.16 ε. In the sixth it is a second
meeting beside a true one.

One, at ε 1e-9 with the escalation at 10 ε, `Ok` with one meeting in both orders,
where the least distance is `1.092 ε`:

- the circle of radius `0.055196530415660354` about the origin in `z = 0`, span
  `(-1.2637589720546043, -1.263005551971964)`;
- the line from
  `(0.016682354959950223, -0.05261516722029046, -9.282157780320445e-10)` along
  `(0.977508981952002, 0.2108937889155596, 0)`, span
  `(-0.003170045317574622, 1.6525130774060525e-8)`.

The point reported is `0.87 ε` past the line's stop.

**The orders can part**, in one draw of two circles at ε 1e-6: with A first `meet`
refuses on a gap of `1.035 ε`, and with B first it answers one meeting.

- A: radius `0.06634832291451383` about the origin in `z = 0`, span
  `(-1.7340682060484818, 4.045325758023373)`;
- B: radius `0.06650893304593035`, centre
  `(-0.07202077564312782, -0.0914566764322837, 1.2142266349631366e-6)`, its angle
  from `(0.16411428767209793, 0.9864413315391756, -3.6191658418106784e-6)` toward
  `(0.986441331484157, -0.16411428761971406, 1.1782915194997765e-5)`, span
  `(1.5305917382361987, 6.28317975942702)`.

The probe is `crates/geom-brep/examples/rv_probe.rs` on the branch
`cpair/meet-probe`, which never merges: `RV_N=70000` at seed `0xa47cf313b1f4db57`
replays five of the six.

## Where

`crates/geom-brep/src/curve_pair.rs` `posed` takes the first carrier's point at
the candidate's own parameter for a candidate with a window
(`WindowSpans::MayPass`). `PlaceRead` then reads that parameter at the span's end,
within the zero of it, and the point stays where it was.

## The question

**Which point does a meeting report when what met is an end of one span**, and is
it one rule in both orders? The end itself is a candidate for it: it is a point of
its span, and both orders name it. It is then up to the escalation from the other
span, as an end that a root's ring holds is.

Readers of the point: `topo`'s `boolean/reduce.rs` (a touch's point, and the
containment asked at it), `boolean/slit.rs`, `census.rs`, and `step-import`'s
`knot_split.rs`. None has been shown to turn an answer on the difference.

**Closes when** the rule is stated on `Meeting`, and a pose of the table above
reports one point in both orders, and the two poses above refuse in both.
