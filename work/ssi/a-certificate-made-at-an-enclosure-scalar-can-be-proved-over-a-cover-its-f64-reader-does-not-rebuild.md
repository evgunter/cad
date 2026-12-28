---
id: a-certificate-made-at-an-enclosure-scalar-can-be-proved-over-a-cover-its-f64-reader-does-not-rebuild
kind: issue
title: an R3 certificate made at an enclosure scalar can be proved over a cover its f64 reader does not rebuild, and only the box count is checked
status: open
opened: 2026-11-30
priority: P3
cost: M
---



Filed by SECTARMS's `sectarms/limb3-halves-cover` lane (PR 7776), from
both of its reviews.

## The exposure

Limb 3's cover of a carrier is not stored. It is a function of the
carrier, the pair and the rung (`ssi::certify`'s `CoverBase::at`), and a
reader re-derives it at `f64` (`counted_chain`). The certificate is
generic in its scalar: `certify_branch` builds the cover at the scalar
it is asked at, and at an enclosure scalar two things the cover's
halving reads are enclosures and not points:

- a link's axis, the carrier's tangent at its span's middle;
- the carrier's point at that middle, about which the padding hold reads
  its box (`CoverBase::open`).

So a certificate made at `Interval` can halve a link its `f64` reader
does not, or the other way round. The reader checks the chain's box
count against the certificate's (`SsiCertificate::tube_boxes`,
`NarrowRung::boxes`), which catches a cover with another number of
boxes and not one that has the same number cut elsewhere.

## What holds today

Both readers of a recorded rung hold `f64` certificates: the search's
accounting (`ssi::branch_tubes`) and the carry
(`pair_section::Tube::of`). An edge certified at rest at an enclosure
scalar (`edge_nurbs::analytic_edge_limbs`) records a tube whose chain no
reader rebuilds. Nothing was demonstrated: no certificate was found
whose cover differs.

The chart arm's chain is a second exposure of the same kind (PR 9744):
`ssi::certify::chart_tube` cuts a pcurve's spans into runs by comparing
their hulls, read at the certificate's scalar, against the graded pads,
so a certificate made at an enclosure scalar could cut its runs where an
`f64` rebuild does not. It is not live either: every chart reader holds
an `f64` branch.

## What would answer it

Either the cover's halving decisions are read at `f64` whatever the
certificate's scalar (they are structure: which spans to cut), with the
boxes themselves still enclosed at the scalar; or the certificate
records the cuts. The first keeps `SsiTube` a record of limb 3's chosen
inputs.
