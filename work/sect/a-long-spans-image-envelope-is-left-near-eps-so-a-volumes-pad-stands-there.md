---
id: a-long-spans-image-envelope-is-left-near-eps-so-a-volumes-pad-stands-there
kind: issue
title: At 1e-9 a donut's volume pad is 9.0e-8 where main's was 4.4e-9, since at a long span a pcurve's envelope is left near eps
status: open
opened: 2026-12-27
priority: P2
cost: M
---


Found by the sweep suite on PR 11224, whose fitted sections hold
long spans where main's held one for every step of the march.

## What

A volume read over a trimmed wall is padded by the envelope of each edge's
image in the wall's chart (`chord_envelope`, `crates/topo/src/props/quad_lane.rs`):
a proved bound on how far the image's curve stands from the edge's. No
subdivision of the reading takes that part away. Two bodies whose volumes
are right read a wider pad for it:

| Body | ε | main's pad (21a0932144) | PR 11224's |
|---|---|---|---|
| donut ∪ prism | 1e-9 | 4.4e-9 | 9.04e-8 |
| donut ∪ prism | 1e-6 | 4.2e-6 | 1.1e-5 |
| donut ∪ prism | 1.37e-12 | 9.1e-11 | 2.211e-10 |
| wavy loft ∩ cone frustum | 1e-6 | 4.3e-9 (13ba55f33c) | 1.08e-6 |

- The donut's volume is within the pad of a figure read by slices, in both
  orders at all three, and the reading meets its resolution as main's does.
- `a_donut_and_a_prism_unite_in_either_order` asks that the reading stops at
  `Met`, that its pad is no wider than `Met` allows, and that the volume agrees
  with the slices. It limits no pad near a reading, so it does not see this.
- The pads were 5.13e-8 and 2.08e-10 until the gaps between samples were
  measured before the fit (`sampled_between`) and a net's rate was read over
  its span (`stretch_rates`). Which of the two moved it was not isolated.
- A fit held to a 256th of ε and not a 64th (`FIT_MISS`,
  `crates/geom-brep/src/ssi/fit.rs`), tried before those two changes, brought the donut's pad to 8.6e-9 at 1e-9,
  4.5e-6 at 1e-6 and 6.6e-11 at 1.37e-12. It takes about a quarter more spans
  at 1e-6 and two fifths more at 1e-9. It leaves the loft's pad near where it is.
- The loft's stops at its floor short of the resolution, so
  `spline_subtract_intersect_census` lists it as unmeasured. Its volume is
  main's to 1e-10. The loft is unmeasured in two operations at 1e-6, the
  intersection with the cone and the cone less the loft (0.012435470770, pad
  1.08e-6; main 0.012435470778, pad 4.3e-9).

## Why

Read from the code, and not followed in a run: the envelope is the hull of
`S(P(t)) − C(t)` (`run_fitted_checks`, `crates/geom-brep/src/pcurve_cache.rs`), which
certifies once it is under ε and is not cut further. Over a short span the
first hull is already thousandths of ε. Over a long one it is refined until
it passes, and stands near ε.

## Done when

The envelope a volume is padded by is a bound near the miss itself, with
what that costs measured, or the README says why it is left at ε. Then the
census's unmeasured entries go back to what they were.

**A donut and a tilted square rod at ε 1e-6** (`germ_torus_rods`, seed
`0x9b2dcb33e7acee31`, rod 12), asked at the suites' 1024 ε: `A ∖ B` reads
± 6.4e-5 here and ± 2.3e-7 on main, both met. Its middle is 5.5e-7 off the
donut less the rod's share, integrated line by line apart from the kernel, and
2.2e-9 off on main. Asked at ε it is 2.0e-9 off, in ± 8.4e-7. The bodies are
right; the row had held `vol(A ∖ B) + vol(A ∩ B) = vol(A)` to 1e-8 of the
volume at the wide width, and now asks at 10 ε and allows the pads.
