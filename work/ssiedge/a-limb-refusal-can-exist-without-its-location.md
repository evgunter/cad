---
id: a-limb-refusal-can-exist-without-its-location
kind: issue
title: certify_located silently reads a limb refusal with no spans as unlocated, and nothing enforces certify_branch's 'a limb-1 or limb-2 refusal is located'
status: open
opened: 2026-12-10
priority: P3
cost: M
refs: [a-rational-walls-plane-three-eps-off-its-edge-is-red-on-main, 8920]
---

(Filed by SSIEDGE's `ssiedge/rational-wall-three-eps` lane, from the
review of PR 8920.)

## What

`certify_branch`'s doc (`crates/geom-brep/src/ssi/certify.rs`) states
that a limb-1 or limb-2 refusal is located on the carrier in `at`
(`Refused`), for `refine::refine_by_certificate`. Nothing enforces it:

- `Refused` is two independent fields, `refusal: Option<LimbRefusal>`
  and `spans: Vec<RefusedSpan>`. `limb_verdict` writes the first, and
  each limb pushes the second (or forgets to) at its own site.
- `certify_located` reads a refusal recorded with no spans as a
  refusal refinement cannot locate (`at: None`), silently, so
  `certified_states` returns it at the first fit.

That is how the red that PR 8920 fixed hid. #7738's
`chart_domain_limb` refused through `limb_verdict` and pushed no span,
so refinement stopped at the first fit on a rational wall's edge
branch. Nothing failed except a slow-set test, which only the nightly
runs.

## The suggestion (from the review)

Give a located refusal one constructor that takes its spans, so that it
cannot exist without them, and keep the unlocated refusal (a margin
that is no number) as its own kind. A limb that refuses without a
location then has to say so, rather than drop it.
