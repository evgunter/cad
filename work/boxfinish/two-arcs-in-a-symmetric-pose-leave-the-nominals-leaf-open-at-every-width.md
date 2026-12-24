---
id: two-arcs-in-a-symmetric-pose-leave-the-nominals-leaf-open-at-every-width
kind: issue
title: Two arcs of one circle in a common symmetric pose build over a box and leave the leaf that holds the nominal open at every width, since a point picked to show their run meets an end there
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P2
cost: M
---

Found by the review of PR 10757 (probes: `review/one-witness` at 81d12841a6).

`curve_pair::closed` shows that two arcs share a run by a point inside both,
taken from the spans' middles and the middles of what their ends cut off
(`Span::witness_params`). Where the nominal puts such a point at the other arc's
end, no box that holds the nominal decides it. The pair is a run all the same and
the build goes on, but the reading stays open on the log, so the drive refuses
that leaf, however small.

**Measured at `meet`**, `Sym<Interval>`, ε 1e-9, ±1e-6 on the second arc's place:

| arcs | first order | second order |
|---|---|---|
| half rim, and a half rim a quarter turn on | open: `SpanRead::On`, `MeetRead::Same` | open, the same |
| the same, 1e-4 rad further | nothing open | nothing open |
| `(0, 1)` and `(s, 0.9)`, `s` about 0.5 | open | nothing open |

The last row says that whether a leaf certifies can turn on which arc is named
first.

**Who meets it:** arcs drawn on common angles, so halves and quarters of one rim.
No document is known to: a disc turned on another is stopped before
(`a-disc-turned-on-another-of-its-radius-is-refused-or-left-open-over-any-turn`).

**What may cure it.** Two lines read their run by its length (`Pose::Run`) and pick
no point. Two arcs of one circle have a length along it as well, so one reader
would ask one question, and the witnesses would go for every closed form. What
has to be settled for it (read, not tried):

- **Up to two runs.** Two arcs that together pass a full turn overlap twice, and
  the reader names one today.
- **The turn.** The overlap of two arcs is read on a copy of one of them, and
  which copy is a choice that a box can stand across. It has to be read on every
  copy that can reach, as `Span::place_root` does, or by a bound with no choice in it.
- **Two frames.** The second arc's ends in the first's parameter are feet, an
  `atan2` on a circle, so the length may stay open where the form does not reduce
  (`work/conic/a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box`).
- **An ellipse's length** is no multiple of its parameter: its least speed gives
  the bound that shows a run.

**Done** when the first and last rows of the table leave nothing open, in both orders.

## Closed

`curve_pair::arcs_run` reads the run of two arcs of one conic by its length
along it, and no point is picked. What had to be settled:

- **Up to two runs.** The length is the longest overlap over every copy. One run
  is named, as before.
- **The turn.** The nearest copy's overlap is the longest there is, so "no run"
  is asked of it, with the middles' distance taken round the turn. "A run" is
  asked of the one copy that its point is taken from. Where those two part over
  a box and neither holds, the pair refuses.
- **Two frames.** Where two arcs meet end to end the length is what their widths
  leave of a turn, with no angle in it. Elsewhere the angle's second-order
  remainder stands beside a length that is not near nothing.
- **An ellipse's length** is bounded by its least speed for a run and its
  greatest for none.

Two lines whose overlap is not decided past the band still ask
`Span::witness_params`, as do two spans of one spline.
