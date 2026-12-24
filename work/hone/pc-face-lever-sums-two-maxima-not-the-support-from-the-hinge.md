---
id: pc-face-lever-sums-two-maxima-not-the-support-from-the-hinge
kind: issue
title: The plane×cylinder ruled row levers its tilt loosely four ways: summed maxima, the larger side both ways, a ball's 3-D distance, and a datum off the section
status: open
opened: 2026-10-08
priority: P3
cost: M
---

Re-filed from `whole-turn-conic-reach-over-states-a-rim-faces-lever` (its N-1), which closed on the span-bounded conic reach.

## What

`intersect::plane_cylinder_ruled` levers `pc_axis_plane_parallel` at
`|c|·(Reach::hinge_lever + Reach::turn_lever)` (`geom_brep::extent`). On a
`Reach::Face` that is the sum of two maxima:

- the face's axial reach from the hinge's station;
- its Euclidean reach from `at` plus `at`'s own distance across the wall, standing in for the reach across the wall from the hinge.

They peak at different points of the face. Both are sound, but the sum serves a conic where the exact offset of the real plane from the rulings' plane over the face is in the band.

**Evidence.** `crates/geom-brep/tests/span_reach_differential.rs`, 10,000 cylinder patches per caller:
- head serves a conic against an in-band truth 16 times (chord_join) and 9 times (germ), every one shared with main;
- 16 still serve with the exact reach across the wall from the hinge (the two maxima);
- 9 serve on the Euclidean reach standing in for the cross-wall component.

## The shape of a fix

Read the face's support along `c·a − (1 − cos)·ŵ` from the hinge, one boundary span at a time (`Reach::range_along` takes any direction). On a cylinder face a linear function peaks on the boundary, since every ruling through an interior point meets it. That reads both terms at the same point. It needs `Reach::Face` to carry its boundary spans, because `ŵ`, `c` and the hinge are the classifier's, not the caller's.

Moved from LEVER to HONE on 2026-11-20, by `git mv`, when LEVER merged into HONE: LEVER held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.

## One reader, four looseness terms (2026-12-24, tracker clean-up)

The three rows below are the other terms of the same reading (`intersect::plane_cylinder_ruled` and `geom_brep::extent`'s `hinge_lever`, `turn_lever` and `lever_from`), all still so in the code. HONE's plan already said that they go together. All four are sound and over-refuse or over-serve a conic within the band; reading the face's support from the hinge, signed on each side, answers the first two at once.

## Merged from `face-hinge-lever-applies-its-larger-side-both-ways` (2026-12-24, tracker clean-up)

`Reach::hinge_lever` reads a `Reach::Face` as `max(|above − shift|, |below + shift|)` and the gap applies it in both directions. A one-sided face moves the gap by the tilt times `above` one way and `below` the other. Measured in PR 4280's differential: 622 escalations of the 9,815 poses served. Read the signed range from the hinge's station and decide the bracket's two ends.

## Merged from `ball-lever-reads-the-3d-distance-not-the-axial-travel` (2026-12-24, tracker clean-up)

`Reach::lever_from` levers a `Reach::Ball` at `|pivot − centre| + radius`, the 3-D distance. A tilt moves the served object by the consumed region's axial travel, `ρ`, where the lever reads `r + ρ`; this holds on the cylinder-pair rows too. Lever a ball at its axial reach (`Reach::range_along`), keeping the 3-D distance only where the displacement is radial. Every escalation of a pose served correctly on those rows in `crates/geom-brep/tests/one_sum_differential.rs` is this excess.

## Merged from `plane-cylinder-gap-reads-the-3d-distance-not-the-in-section-stand-off` (2026-12-24, tracker clean-up)

The datum `r − |gap|` reads the axis' 3-D distance from the plane at the foot. In the cross-section the wall stands off by `r·cos β − |gap|`, so the datum over-states it by `r(1 − cos β)`. Reading the in-section stand-off needs the tilt levered from the foot, not the hinge, and a check that the served set stays inside today's. It moved `section_reads_at_the_reach::a_tangent_cut_turns_about_its_rulings_hinge_not_its_foot` from `0.8·ε` to `0.6·ε`; restore the pose if the argument still separates there.
