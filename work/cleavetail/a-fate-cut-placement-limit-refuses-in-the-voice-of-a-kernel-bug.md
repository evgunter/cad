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

`crates/topo/src/boolean/fate.rs:395`, `impl From<CutError> for
BooleanError`, turns every placement limit of a fate cut (`Limit`,
`fate.rs:322`) into `ClassificationInvariant { what: limit.what() }`.
That variant is the voice of a kernel bug: an invariant the kernel
broke. A placement limit is not one; it is a geometry the corner
reading does not part, and the refusal should say so in a typed
variant a caller can tell from a defect. The containment fallback
already treats a limit as one (`boolean/ops.rs:8267` keeps the face
uncut and records it); the section path, which has no such fallback,
refuses with the invariant's words.

`Limit::NoCorner` ("a fate cut's end lies in no corner of the dropped
face", `fate.rs:935`) is reached by at least these limits of the
reading, none of them a broken invariant:

- **A spline or spiric bound.** Its bend carries no bound
  (`geom_brep::BendBounds::Unbounded`), so a kept edge leaving along it
  at first order is not read one order down (`corner_holds`'s
  `Holds::Along`) and falls to the secant pass, which can find no
  corner.
- **A tie.** A kept edge leaving along either bound of a corner with
  an equal bend reads `Holds::Tied`; where it does not run along that
  bound to the cut's other end, `place` refuses rather than read the
  secant (`fate.rs:930`), whose verdict there would follow the two
  edges' lengths rather than their sides.
- **A reflex cusp.** Where a corner's two curved bounds leave along
  one ray and the face takes the reflex side, `wraps` reads only a
  dangling edge or two straight edges at a tip, so the corner is read
  as the cusp between the bounds (`fate.rs:677`, `wraps()? || both`),
  and a direction off the ray, its sides of the two bounds opposite,
  never reads `both`: the corner holds nothing the face holds.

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
