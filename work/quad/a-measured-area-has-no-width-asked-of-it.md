---
id: a-measured-area-has-no-width-asked-of-it
kind: issue
title: A measured area may be a hundred thousand times too wide, and nothing asks for less or says so
status: parked
opened: 2026-12-24
priority: P1
cost: H
blocked_on: [a-claim-on-a-volume-stays-open-on-an-area-that-no-round-narrows]
---


Left over from
`a-resolution-is-met-by-a-volume-metered-at-the-middle-of-a-wide-area` (LATHE,
PR 10431). It is main's.

A resolution asks for a width of the volume. The area comes back beside it with
whatever width the lanes gave it, in `area_pad`, and `stop` says nothing of it.
On an ordinary wall that is about 1.5% (6.346 ± 0.095). On the walls with steep
weights in that row it is ±1.7e6 m² to ±1.2e12 m² for 6.35, on main and with
the PR alike, under `Stop::Met`.

The patch lanes read a face's area once a call, by a rule that no later round
narrows (`AreaRounds::Held`), so going on does not help there.

## Decided (Ev, PR 11412, 2026-12-26)

A question names one quantity, and its answer holds that quantity alone. An
area's resolution is an area, with no least one from ε. The rule and its
reasons are DESIGN `[tolerance.measure]`; the designers' reports are on
`analysis/design-fork/a-measured-areas-width`.

## To build

- The quantity in the question's type, so that a sign or a claim on an area
  does not typecheck. An area question carries a width in m² and a budget, and
  answers with its own stop. No new refusal.
- An area question is ranked, and stops, by the area's width. It waits on
  `a-claim-on-a-volume-stays-open-on-an-area-that-no-round-narrows`, which
  makes the area something that the walk refines.
- `SignCertificate::measure` takes the certificate by value, so it answers
  once. Asking for both quantities wants it borrowed, with its rounds kept.
- The readers: `demos/tour` (its printed area has no width; `cutaway` checks its
  area pads after the fact and can now ask), `demos/wild`, the Python binding,
  `docs/GUIDE.md`, and `mesh::validate::check_volume`, whose slack is the area.
- `mass_properties_structural` stays as it is: it has no width to state.
- Then `purchasable-area-tightness-valve` closes.
