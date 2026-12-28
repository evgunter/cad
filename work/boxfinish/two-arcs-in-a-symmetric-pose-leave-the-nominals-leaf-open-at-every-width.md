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

- **Up to two runs.** Each copy of the second arc has its own length. A run is
  one copy past the escalation at every member, and "no run" is every copy short
  of it. Where neither holds over a box the pair refuses. One run is named, as
  before, and a box and its member may name different ones.
- **Two carriers.** They are one only within the band, so a copy is bounded by
  its ends' nearest points on the first carrier, and by no angle of a middle.
- **An ellipse's length** is bounded by the least and the greatest speed between
  the copy's ends, since the two copies can lie where the speeds differ.
- **A joint.** Its own angle is not read: the copy there is the meeting of two
  ends, and the one left runs between the two far ends.

Two lines whose overlap is not decided past the band still ask
`Span::witness_params`, as do two spans of one spline.
