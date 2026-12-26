---
id: an-undecided-reading-at-rest-ends-as-a-defect
kind: issue
title: The ChartWinding, ImageIdentity and Sector checks end in the defect ending whatever they read: undecided at rest, and at a build over a carrier the caller may supply
status: open
opened: 2026-10-27
priority: P2
cost: M
design: true
refs: [who-placed-it-is-read-off-the-description-not-the-door]
---


## Finding

Raised by the designer pair on `who-placed-it-is-read-off-the-description-not-the-door`. Both designers verified it against main `86589d04`. It is off that fork's question for every check except incidence.

`PcurveCheck::routing` (`crates/geom-brep/src/pcurve_cache.rs`, the arm naming the placement integer and the stored copies) routes `ChartWinding`, `ImageIdentity`, `ChartIncidence` and `Sector` to `Routing::Unsized(Unsized::Defect)`.

`Unsized::recourse` (`crates/geom-brep/src/recourse.rs`) ends every arm of `Unsized::Defect` in the defect ending, the undecided arm included, at every door. So an undecided reading of any of these four at rest says "a kernel defect or a damaged file".

DESIGN `[verdicts.consumers]` says: "At rest, only a definite contradiction of what is stored is a defect." It also says that in band refuses with the decision's own lever.

Incidence is settled by the `[ev]` fork on who placed a carrier: an in-band read ends in the lever at every door. `ChartWinding`, `ImageIdentity` and `Sector` keep the conflict.

## The question

For an exact check of a stored copy, what does an undecided reading at rest end in? There are three readings:
- the decision's lever, as DESIGN's sentence reads;
- the last resort;
- or the defect ending stands, because the kernel wrote the copy exactly and an undecided re-read of its own exact write is the kernel's. In that case DESIGN's sentence needs its exception stated.

## Merged from `pcurve-winding-incidence-and-sector-refusals-end-as-a-kernel-defect`

The same arm of `PcurveCheck::routing`, read at a build. These checks read
a carrier that the caller may have supplied, and nothing excludes it, so
"this is a kernel defect" may be false there
(`work/encl/a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids.md`
is the census).

One refusal is plainly in question. `PlacementTurnsExceeded` is raised
where an edge's span sits more than 2³¹ whole turns from its chart's
window, a carrier parameterized far from zero. It decides `ChartWinding`,
so it ends as a defect, although restating the parameter repairs it. Decide
whether it takes the carrier-domain lever (`Lever::CarrierDomain` in
`PcurveCertifyError::decided`), and say why the arm's other refusals stay
a defect.

## Read 2026-12-26 (nothing run)

What "undecided" is, check by check, since it differs:

- **`ChartWinding`**: never a mark in band. `Placement::turns`
  (`pcurve_cache.rs`) takes the lower copy wherever the walk stops with two
  branches either side (`WalkStop::astride`), in band or on the mark. It
  escalates only with `astride: None`, which `geom-core`'s `period.rs`
  documents as a gap that names no mark (no finite number) or one past
  `i32`. So the lever ending has no band to offer here.
- **`ImageIdentity`**: real band reads of stored numbers, in the
  focal-section identity: the stored sense and the tube rate against ±1,
  metered at their arms. The `|β| < 1` read is taken at
  `Band::enclosure_sign()`, so by sign alone.
- **`Sector`**: a freshly minted image's undecided sector does not reach
  this ending: `general_lane_refusal` renames it `GeneralLane`, which is
  "not yet". A stored row keeps `Sector`.

On `PlacementTurnsExceeded`: it is raised for the narrow case of a midpoint
that sits ON a mark whose upper branch passes `i32::MAX`. By the `BranchMiss`
docs a midpoint further out than that decides no mark and so ends as the
undecided `ChartWinding` escalation. A lever for "parameterized too far from
zero" put on `PlacementTurnsExceeded` alone would likely miss most of that
case.
