---
id: a-fate-cut-placement-limit-refuses-in-the-voice-of-a-kernel-bug
kind: issue
title: A fate cut's placement limit (Limit::NoCorner, SeveralCorners, …) refuses as ClassificationInvariant, the voice of a kernel bug, where the cause is a limit of the corner reading
status: open
opened: 2026-10-31
priority: P2
cost: M
---


Found by PR 5852's review.

## What

`crates/topo/src/boolean/fate.rs`, `impl From<CutError> for
BooleanError`, turns every placement limit of a fate cut (`Limit`) into `ClassificationInvariant { what: limit.what() }`.
That variant is the voice of a kernel bug: an invariant the kernel
broke. A placement limit is not one; it is a geometry the corner
reading does not part, and the refusal should say so in a typed
variant a caller can tell from a defect. The containment fallback
already treats a limit as one (`boolean/ops.rs:8267` keeps the face
uncut and records it); the section path, which has no such fallback,
refuses with the invariant's words.

`Limit::NoCorner` ("a fate cut's end lies in no corner of the dropped
face", `fate.rs`, `place`) and `Limit::SeveralCorners` are reached by
limits of the reading, none of them a broken invariant. The corner
reading (`geom_brep::claim::corner`) orders a kept edge and a corner's two
bounds by where they stand, splines, equal bends and a cusp's reflex side
among them. What is left:

- **An edge along a bound that does not end where the cut does**: `place`
  refuses it.
- **An edge that stands over a bound** along the face's normal
  (`Holds::Over`).
- **An end that two corners hold.** Measured: three of 80 pairs of prisms
  that share a corner with headings 1e-7 rad apart, `B ∩ A` of the first
  prism over `z ∈ [0, 1]` with the second flush on it. One: the first's
  corner has edges heading −90° (a line, 0.61 m) and 0° (curvature −1,
  0.5063 m), the second's −90° (curvature −0.7, 0.47 m) and 135°
  (curvature 1.6, 0.39 m), both turned 1e-7 rad. The other five
  operations of that pair do not refuse so.

The same voice, for a different limit:
`work/cleave/a-glued-slit-intersection-refuses-a-classification-invariant-since-5505.md`.
The family's rows: which of `ClassificationInvariant`'s states are
bug-only is
`work/cleavetail/classification-invariant-family-types-bug-only-states-against-d9-row-4.md`'s
question, and
`work/topo/contain-refusals-on-a-sound-face-reach-the-boolean-as-a-classification-invariant.md`
is the same voice for containment's reachable refusals.

## Shape of a fix

A typed refusal for a fate cut's placement limit (a `BooleanError`
variant or a typed reason on an existing one), carrying the `Limit`,
whose words say the cut was not placed rather than that an invariant
broke; `ClassificationInvariant` kept for what is one.

## Two more limits in the voice (2026-11-01, CLEAVE `cleave/orbit-readings-read-the-beside-tie`, PR 6184)

`boolean/insert.rs` refuses two states of the orbit's tie reading as
`ClassificationInvariant`, each a limit, not a broken invariant, and
each saying so in its text ("a limit, not a broken invariant: …"):

- `strut_anchor`: two struts hung at one vertex whose lower germs lie
  along one direction on two sides of it (`CutOrder::Tied`, read). A
  strut along the line beside a ring's two edges, sharing its vertex
  with another pair's strut, would reach it; no pose does.
- `tied_held`: two runs tied at one end unread whose far ends the tie's
  reading orders. The doc argues the answer (nested, not held); no pose
  reaches it.

Neither is raised over the whole topo suite (PR 6184's reviews). A
typed limit here would move them with the rest.

- 2026-11-03 — moved from CLEAVE to CLEAVETAIL by `git mv` when CLEAVE closed, id and body unchanged (CLEAVE had no dispatchable row above P2 left, and CLEAVETAIL is its own tail on the same ground; Ev, in chat).

## One more limit, `Limit::RingUnread` (2026-12-23, PR 10130)

The cut winds a ring it closes by the ring's own edges
(`fate::winds_ccw`, `crates/topo/src/boolean/fate.rs`). Where an edge has
an area only as a certified enclosure, a spiric or a rational spline, and
no enclosure of it can be built, the cut has no winding: always at a scalar
that does not certify (a dual), and over some spans at any
(`crate::loop_winding`, `Unwound::Uncertified`). On valid input the section
path then refuses `ClassificationInvariant`, "a fate cut closes a ring an
edge of which has no certified area", and the containment fallback records
the face uncut and builds, which no reader is told
(`borders/no-reader-reads-a-fallbacks-uncut-faces`). By reading; no body
was driven to it.
