---
id: a-whole-face-verdict-is-minted-only-from-the-face
kind: unit
title: A whole-face verdict is a type with one mint that takes the face, so a corner's neighbourhood Zero cannot be handed to what keeps, merges or lumps a face
status: dispatched
opened: 2026-11-30
priority: P1
cost: M
branch: oneround/whole-face-verdicts
parent: unsourced-levers-await-a-source
---


Built on PR 7634's branch beside `a-sector-bound-is-a-departure-record-not-a-scaled-vector`. Letter M; a dual review (sequential).

**Why.** PR 7634's second sentence levers a corner's verdict at the lesser of its two edges' far distances only "when used over the part where both run"; a verdict used over a whole face reads the face. Ev asked whether the sentence as first sent was invalid for a valid consumer; it was (a flat face 100 deep with a vertex mid-side, a plane through the side tilted 0.5ε per unit: the divider reads a Zero at lever 1 and the face stands 50ε off at depth 100). Both designers then checked whether a function can write a whole-face verdict without the face, and it can today:

- the boolean's is `Coincident::Glued(CarrierRelation)`; `CarrierRelation` is a plain public enum and `fan::meeting` takes it as an argument its caller supplies;
- the split's is `ParallelFace`, documented as decided "over its face extent"; `splitting::rules::apex_reading` mints it at a bound's lever (`bound.reach.lever()`), the tangent-plane path at `face_extent`.

Three readers act on a whole face today and each reads the face (the boolean's glue door, the split's coplanar rule, the link's fan), so nothing is known wrong; nothing stops the next one.

**Wanted.** Whatever keeps one of two coincident faces, merges or lumps a face, or treats a face as lying in a plane takes a whole-face verdict in its signature: a type with private fields and one mint, a door that takes the face and levers at its far distance (the pattern exists: `geom_brep::ParallelNormal`, whose only mint is `normal_alignment` and which carries the arm it was decided at). A neighbourhood Zero is then a different type and cannot be handed in.

**To settle in the unit:** every function in the boolean and split lanes that keeps, drops, merges or lumps a face or reads a sector as lying in a plane, listed, each taking a whole-face token or said why not; every reader of `ParallelFace`, `CarrierRelation`, `SideCode::On` and `PlaneSide::On`; whether the split's graze at a cone's apex acts along the ruling past the corner's arm (then it levers at the face's extent along the ruling, through the face's door); `PairRecord::coplanar`'s doc, which over-claims four neighbourhood codes.

**Acceptance.** A compile-fail row for each whole-face actor handed a neighbourhood verdict; no public constructor of a whole-face verdict but the mint. Any lever that lengthens is measured per decision against the base at ε 1e-9 and 1e-12 on the f64 and `Interval` lanes; a verdict that moves is reported with its direction, and **a class of valid bodies that newly refuses goes to Ev on the PR before it lands** (PR 7140).
