---
id: main-red-the-boolean-twins-row-reads-a-search-stepped-in-the-band-as-off-scale
kind: issue
title: Main red: the boolean twins row reads a search stepped in the band as off scale, and its repair branch leaves the row red on another margin
status: closed
opened: 2026-12-23
closed: 2026-12-23
pr: 10148
priority: P3
---

`rim_dim_boolean_twins::boolean_margin_streams_scale_linearly_with_the_model`
(`crates/topo/tests/rim_dim_boolean_twins.rs:154`, a `probe`-feature row
that only the nightly runs) is red on main. It wants the millimetre twin and
the metre twin of two box subtracts to ask the same questions the same number
of times, at margins that scale by a thousand. Found by ONEROUND on PR 9907.

## Which merge

PR 9799 (`b9913ee152`): the row passes on its first parent `46999ec169` and
fails on it. That PR added `curve_face::stretch::near_surface` and its
predicate `curve_face_near_surface`.

| main at (ends of each range run, and one merge inside) | the row |
|---|---|
| `46999ec169` | passes |
| `b9913ee152` (PR 9799) to `3ae875e31c` | red: decided 210 times at mm, 216 at m |
| `1ec8ee4011` (PR 10097) to `c6ae15a3dd` | red: the counts agree, the margins do not scale (1.0390625e-8 at both) |

## Why

`near_surface` looks for where an edge leaves a face's surface by probes a
fraction of the band's escalation apart. Its margins are set by the band and
not by the model, so they are the same number at every scale. That is the red
since PR 10097.

Before it, the counts differed too. All fourteen crossings (an edge square to
the plane it crosses, in both subtracts) leave the plane at the sine 1, so
the fourth probe, eight quarters of the escalation along, stood on the
threshold itself, 2e-8 at the
default ε. Rounding put it on or off by the coordinates' size. Read off, the
search closes in 6 probes; read on, it doubles once more and takes 9.

- 12 of the 14 differ. The corner subtract's edges ending at `(2, 2, 2)`, for
  one, crossed at their middle: 12 probes at mm, 15 at m. The two that agree
  are the edges from `(1, 1, 1)` toward `x` and toward `z`.
- **No other question's verdict differs.** With the count of
  `curve_face_near_surface` (and of `curve_face_stretch_order` beside it)
  allowed to differ at `b9913ee152`, the rest of the row passes: every other
  predicate's verdicts agree in order. Only the tied probe's reading differs,
  and with it the run's end, by an eighth of an escalation.

PR 10097 steps by `29/128` of the escalation, which removes the tie.

## The branch that deletes the search leaves the row red

`scalar/a-searchs-probes-are-not-the-bodys-questions` (at `6934e90c20`, for
`main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing`)
deletes `near_surface` and reads the whole span. Merged onto `c6ae15a3dd`, the
row is still red, on `curve_pair_pose_parallel` alone: `0.99999998` at m and
`0.00099998` at mm, off by 2e-5. Main without the branch does not report it.
The margin is a length less two escalations
(`crates/geom-brep/src/curve_pair/pose.rs`, `route`), so it scales but for the
band's part.

## What would close it

The branch's landing, and an answer to that margin. Either the row compares a
margin with the band's own part put back, or the predicate goes on the row's
`KNOWN_NONLINEAR` list with that reason. Which one is not decided here.

## Closed (2026-12-23, PR 10148)

The row passes, and its test is unchanged. `near_surface` is gone. How much
of the edge is read about a crossing is now chosen by a search that leaves
neither decisions nor K samples (`Stored::part_about`, ledger row F60). The
edge is not read whole either, so `curve_pair_pose_parallel`, off scale at
`6934e90c20`, is on scale again **by the poses that this row asks**. The
part's length is set by the doubling against the band, so it does not scale
with the model, and that margin holds half of it. The row's crossings are
read, and not measured, to stand far enough from every trim edge that no edge
reaches that margin. A twin whose crossing stands near its trim could be red
again
(`work/scalar/a-crossings-record-turns-on-how-far-its-edge-runs.md`).
