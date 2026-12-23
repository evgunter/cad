---
id: a-reached-cap-has-no-typed-refusal-of-its-own
kind: issue
title: A cap reached has no typed refusal of its own: each cap types its own, some stand as Limit (the not-yet class), and the caps are fixed constants
status: open
opened: 2026-12-11
priority: P1
cost: H
design: true
---


## The finding

Every iteration or work cap in the kernel types its own refusal:
- the image function's knot-insertion cap: `IMAGE_ROUNDS`/`IMAGE_KNOTS`, `ImageRefusal::Miss`, in limb 2's words, on PR 7537's `carrier_image.rs`;
- the SSI sweeps' `CellBudget`;
- the box drive's `Budget`;
- the measurement door's budget (`[tolerance.measure]`, the only caller-stated one);
- the trimmed quadrature lane's `TRIM_IMAGE_SPANS` (PR 7537's `props/quad/trimmed.rs`): a face under a `General` trim image of more than 1024 knot spans refuses as `PropsError::QuadratureUnsupported`, which a body's validation reads as the not-yet ending ("the kernel cannot yet measure a face of this kind").

They stand under different classes:
- Some render the not-yet ending (`geom_core::ladder::Ending::NotYet` → `Refusal::Limit`; `geom_brep::recourse::not_yet`), which is for a way through the kernel has not written.
- Some read as something else entirely: `work/boxfinish/a-budget-refusal-drops-the-node-it-stopped-on.md`, `work/certread/a-gate-rejection-of-a-decided-enclosure-bisects-to-budget.md`.
- The image cap reads as a refusal of the edge.

Every cap but the measurement door's is a fixed constant.

## Decided (Ev, PR 8918, 2026-12-11)

- **A cap reached is a typed failure, never a panic.** "It will always be possible to have something complex enough that it exceeds iteration caps."
- **There is one consistent typed way to say a cap was reached.** "We should have a consistent way to indicate typed failures because of hitting a cap."
- **It is not "not yet".** "If 'not yet' is for things that aren't implemented, i don't want it here, if it's something that will always remain reachable in principle." A larger cap reaches it, so it is its own class, apart from the not-yet ending.
- **The caps become configurable.** "The caps should eventually be configurable."

## What is owed

- The design: one cap-reached refusal. It names the cap and its value and carries how far the work got. It gets a standing and an ending of its own, whose recourse is the cap. Caps are read from options rather than constants.
- A census of the kernel's caps, moved onto it.

The first user is SSIEDGE's follow-on to PR 8918: on a spline chart, an image whose refinement reaches its cap ends with this refusal and never refuses the edge.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  Ev decided on PR 8918 that there is one way to say it, and each new
  cap adds another.
