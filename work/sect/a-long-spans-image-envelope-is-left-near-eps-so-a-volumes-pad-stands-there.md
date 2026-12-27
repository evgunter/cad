---
id: a-long-spans-image-envelope-is-left-near-eps-so-a-volumes-pad-stands-there
kind: issue
title: At a long span a pcurve's envelope is left near eps, so a volume's pad stands there where a dense carrier's was thousandths of it
status: open
opened: 2026-12-27
priority: P2
cost: M
---


Found by the sweep suite at ε 1e-6 on PR 11224, whose fitted sections hold
long spans where main's held one for every step of the march.

## What

A volume read over a trimmed wall is padded by the envelope of each edge's
image in the wall's chart (`chord_envelope`, `crates/topo/src/props/quad_lane.rs`):
a proved bound on how far the image's curve stands from the edge's. No
subdivision of the reading takes that part away. Two bodies whose volumes
are right read a wider pad for it:

| Body | ε | main's pad (13ba55f33c) | PR 11224's |
|---|---|---|---|
| donut ∪ prism | 1e-6 | 4.2e-6 | 1.1e-5 |
| donut ∪ prism | 1e-9 | 4.4e-9 | 5.1e-8 |
| wavy loft ∩ cone frustum | 1e-6 | 4.3e-9 | 1.08e-6 |

- The donut's volume is within the pad of a figure read by slices, at both,
  with the donut first. The row's limit on the pad is moved at 1e-6 alone, so
  at 1e-9 the row fails.
- The loft's stops at its floor short of the resolution, so
  `spline_subtract_intersect_census` lists it as unmeasured. Its volume is
  main's to 1e-10.
- A fit held to a 256th of ε and not a 64th (`FIT_MISS`,
  `crates/geom-brep/src/ssi/fit.rs`) brings the donut's pad to 4.1e-6 at 1e-6, for a
  quarter more spans. It leaves the loft's where it is.

## Why

Read from the code, and not followed in a run: the envelope is the hull of
`S(P(t)) − C(t)` (`run_fitted_checks`, `crates/geom-brep/src/pcurve_cache.rs`), which
certifies once it is under ε and is not cut further. Over a short span the
first hull is already thousandths of ε. Over a long one it is refined until
it passes, and stands near ε.

## Done when

The envelope a volume is padded by is a bound near the miss itself, with
what that costs measured, or the README says why it is left at ε. Then the
donut's limit and the census's two entries go back to what they were.
