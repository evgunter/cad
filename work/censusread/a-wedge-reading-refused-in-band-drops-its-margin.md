---
id: a-wedge-reading-refused-in-band-drops-its-margin
kind: issue
title: A wedge reading refused in band drops its margin, so a poisoned margin reports as in band
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Found by the review of PR 9625 (HONEONE, `honeone/one-wedge-reader-on-a-line`, style fold 7), filed in its fix pass.

## What

A wedge reading's refusal carries the margin it was decided on
(`census::WedgeRefusal::Undecided(Indeterminate)`), which ranks a limit
ahead of a reading in band (`WedgeRefusal::refusal`, a poisoned margin
included). The two tier-3′ findings that report it keep only
`TouchUnread::InBand`:

- `census.rs` `edge_in_own_face`: a `strictly_inside` probe that refuses
  sets `in_band`, and the wall-side decision's `Err(_)` and `wedge`'s
  `WedgeRefusal::Undecided(_)` both become `TouchUnread::InBand`, so
  `FaceThroughEdgeWedgeUndecided` reads in band whatever the margin was.
- `census.rs` `sides_finding` (passes 5 and 5′, through `line_wedges` and
  `curved_overlap_sides`): `Err((_, WedgeRefusal::Undecided(_)))` becomes
  `TouchUnread::InBand` on `CoincidentWedgesOverlapUndecided`.

So a margin that is not a number, which the ladder ranks as a limit,
reaches the user as "in band", the recourse for a reading at the
tolerance, not for a scale the reading cannot meter. `TouchUnread` is
`Copy` and carries no margin; the limit reasons it has (`Unanalysed`,
`Degenerate`, `ChordScale`) each name a different cause.

## Owed

Carry the cause: a `TouchUnread` reason for a limit read off the
margin (or the margin itself on the two findings), set where the
refusal is mapped, with a row per finding that feeds it a poisoned
margin; or a row showing the margin cannot be poisoned at these sites.
