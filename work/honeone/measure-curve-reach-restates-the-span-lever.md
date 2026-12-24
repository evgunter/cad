---
id: measure-curve-reach-restates-the-span-lever
kind: issue
title: editor-core's measure curve_reach restates the edge span lever, and has drifted from it
status: closed
opened: 2026-10-06
closed: 2026-12-24
priority: P4
cost: E
---


Found by PR 4118's third full review (S2).

## What

`curve_reach` (`crates/editor-core/src/eval/measure.rs:513`) bounds an
edge carrier's distance from a point per carrier. That is the same rule
as `geom_brep::Reach::Span`'s `lever_from`
(`crates/geom-brep/src/extent.rs`), which levers an edge's span for the
section classifiers. The two have drifted:

- the circle's radius and the spiric's two radii are read raw here;
- the span lever reads their magnitudes (`abs`).

The values agree on every certified carrier, whose radii are positive.

The drift predates PR 4118: main's `replace_face::pose_reach`, the
lever the span's rule was taken from, already read the magnitudes.

## Why it is not folded into PR 4118

Routing `curve_reach` through the span lever adds the `abs` nodes to
the symbolic forms the measure walks build. The plate's pinned
decision-form count in
`crates/editor-core/tests/m10_sym_profile_interval.rs`
(`the_forms_the_walks_build_are_pinned_per_eps_row`) moves from 16228
to 16234, with a new digest. That re-baselines a symbolic-tier pin, and
it belongs with its own review.

## The shape of a fix

Route `curve_reach` through `Reach::Span::lever_from` (or one shared
per-carrier helper), re-baseline the pinned forms, and say what moved.
Alternatively, decide which reading is right for a radius that the
constructor certifies positive and use that reading in both places.

Moved from TWICE to HONEONE on 2026-11-20, by `git mv`, when TWICE merged into HONEONE: TWICE held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEONE carries.

## Closed (2026-12-24, tracker clean-up): fixed

`curve_reach` no longer exists. `crates/editor-core/src/eval/measure.rs` `reach_of` reads the face's cover (`topo::face_cover`) and its farthest distance from the origin, so no span lever is restated there.
