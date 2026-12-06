---
id: an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches
kind: issue
title: An interval over a parameter box covers far more than the configurations the document reaches, and each over-wide reading has been repaired at its own site
status: open
opened: 2026-12-05
priority: P1
cost: H
design: true
---



Asked by Ev on two `[ev]` PRs, and filed as one question (2026-12-05).

- PR 7835 (a place read off a value, for the side reader's ray),
  2026-12-04: "is this an instance of the really general issue of 'the
  support given by Interval can be way bigger than the configuration
  space that's actually reachable'? because if so, i don't know if we
  should be adding a fix that only works for this one case".
- PR 7852 (a margin read from its expression's normal form),
  2026-11-30, on whether a decision may read its margin from the form:
  "yes, assuming that there's not a better way to do the information
  flow there".

## What is known

Over a parameter box a value at the box scalar is an interval, and two
values that move together with one parameter are enclosed as if
unrelated. A reading that combines them is then as wide as the box
though at every member it is narrow or exact. This program has met it,
measured, in at least these places, and repaired or proposed to repair
each where it was met:

- **A margin whose parameter cancels in its expression**
  (`a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice`;
  `[ev]` PR 7852; 190 leaves that certify with the form read).
- **The side reader's ray**, built from the moving body it reads
  (`the-side-readers-ray-rides-the-body-it-reads-over-a-box`; `[ev]`
  PR 7835; the unit's draft PR 7848: walls read to ±0.2 where main
  reads ±0.05).
- **A wall crossing's quadratic about the nearest point**, and about
  25 more offsets read twice (PR 7724 and its class row
  `an-offset-read-twice-…`), each re-spelled to read its offset once
  or met with a second spelling (`Real::meet_readings`).
- **A radius gap** `norm − radius` (PR 7370, PR 7686), re-spelled.
- **A foot's gap on a carrier** whose parameter is opaque at the
  symbolic scalar
  (`the-foots-gap-climbs-the-ladder-where-its-clearance-already-decides-the-point-off`).
- **The census between carried members** at plain `Interval`, which
  reads undecided for copies that are apart
  (`the-census-between-carried-members-at-plain-interval-reads-undecided-for-copies-apart`).
- **Three values read wide over a box** on the tour
  (`three-values-read-wide-over-a-box-make-half-the-tour-drives-undecided-asks`).

`docs/ERROR-DESIGN.md` E12 proves identities by form, rejected an
affine scalar, and (PR 7852's body) a mean-value reading was measured
and rejected. E12 itself rejects per-site repair for identities.

## What needs deciding

Whether there is one answer to this, of which the repairs above are
special cases, and which of them should then not be built or should be
unbuilt. Weighed by designers before it goes back to Ev; the record is
on `analysis/design-fork/an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches`.
