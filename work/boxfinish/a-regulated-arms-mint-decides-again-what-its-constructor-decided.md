---
id: a-regulated-arms-mint-decides-again-what-its-constructor-decided
kind: issue
title: A regulated arm's mint decides again what its constructor decided, the spine dispatch has two homes, and a chamfer's arm records a band nothing decided on
status: closed
opened: 2026-12-13
priority: P3
cost: E
pr: 9140
branch: boxfinish/spine-mint
closed: 2026-12-13
---


Found by the delta read of PR 8474 (the spine-token unit), in what its
fix pass wrote. None of it is wrong today; each is a second copy or a
dead arm the fix pass left beside the type it introduced. `arms.rs` and
`battery.rs` are under `crates/sweep/src/blend/`, BAND's ground;
BOXFINISH files it here because its own change minted all three.

## What the read found

- **The cylinder's mint cannot refuse, and still has a refusal.**
  `ArmRecord::regulated(band)` decides the ball radius positive on
  `decided` (`arms::straight_spine`). `Regulated::mint()` then decides
  the same number on the same band again, so `Unminted::Ball` and
  `BALL_PAST_THE_BAND` are reachable from no `Regulated`. Measured: a
  mutant that records `decided: Band::least()` after deciding on the
  run's band turns no row red of 858, so the recorded band is
  unobservable, and
  `m5_pr12_blends::a_band_cylinders_radius_is_minted_on_the_band_it_was_decided_on`
  pins the constructor, not the mint.
- **One dispatch, two homes.** `battery::spine_regularity` and
  `ArmRecord::regulated` each send a straight spine to
  `straight_spine` and a circle to `regular_as`, reconciled by a doc
  sentence ("the same decisions and the same refusals").
  `test_support::regulated` is a third spelling, of
  `battery::regulated`'s rolling-ball branch.
- **A band nothing decided on.** `ruled(band)` takes strips and
  frustums, decides nothing, and records `decided: band`; no mint arm
  reads it.

The mirrored `RegularBand` / `BandRecord` enums and the `ArmRecord`
that `mint()` rebuilds are
`work/germ/an-edge-blend-stores-each-band-fact-twice.md`'s, which has
the evidence.

## What closing it takes

The mint of a regulated arm is total where the constructor already
decided, and its type says so; the straight/circle dispatch has one
home that the battery and the record both call; `decided` is held by
the variants that decided. A row that reads the minted cylinder's
radius against the record's goes red if the mint stops reading what
was decided.

## Closed (2026-12-13, PR 9140)

A regulated arm's mint decides nothing: it mints from the verdict its
constructor holds. Predicate 3 has one dispatch, and the request's kind
comes from one source (`BlendKind`), so a chamfer's arm no longer
records a band nothing decided on (`Unregulated::RollingBall`). A
straight spine's radius has a row of its own, `blend_cylinder_radius`,
with one producer, so `fillet3_spine_regularity` names only the
circle's margin. The single FULL review and its delta read (Opus 5.5)
are taken. The residue is the class row on BAND's slate,
`a-blend-requests-size-is-decided-positive-and-handed-on-bare-so-three-mints-decide-it-again`.
