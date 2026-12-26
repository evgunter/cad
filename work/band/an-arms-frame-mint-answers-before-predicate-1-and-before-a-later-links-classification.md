---
id: an-arms-frame-mint-answers-before-predicate-1-and-before-a-later-links-classification
kind: issue
title: A blend arm's frame mint (frame_about, frame_along) refuses during resolution, before predicate 1 on any link and before a later link's classification
status: open
opened: 2026-12-01
cost: M
priority: P4
---


## Finding

From GERM `[sizes]` S6 (PR 7999, 2026-12-01).

`run_battery_for` (`crates/sweep/src/blend/battery.rs`) resolves each
requested edge whole, in request order (`resolve_link`), and each
link's arm decides its band's frame as it computes:

- `frame_about` (`crates/sweep/src/blend/arms.rs`), in
  `plane_plane_blend`, `plane_sphere_blend` and `Ruling::blend`:
  refuses under `OrthoAxis::V` where the reference lies along the aim,
  or in band of it;
- `frame_along`, in `chamfer_strip`: `frame_about`'s refusal, and one
  of its own under `OrthoAxis::U` where the axis has no decided
  direction.

Both reach the request through `carrier_frame_refused` (`arm_missed`
for a fillet's arms, `framed` for the chamfer strip). So a frame
refusal on link `i`:

- answers before predicate 1 (`radius_headroom`) is asked of any link;
- answers before link `j > i` is classified, so before that link's
  `SpineUnsupported` or `ChamferArmUnsupported`.

GERM's size build once planned a pass order that put predicate 1 and
every link's classification ahead of every arm
(the `[sizes]` build spec (`docs/GERM-SIZES-BUILD-SPEC.md`, deleted when its last stage merged; read it at `358240c112`) §S6). It is not built: no arm
overflows, which was its one reason. The arm's other refusal in
resolution, the ball's `Size::given`, goes when the request's size is
minted once at the door (that spec's §S7, ruled Q1). The frame mint is
then the only arm refusal that answers during resolution.

No request is known that refuses under the wrong name because of it.
The rows that pin the order are
`m5_pr12_battery::an_uncovered_pair_refuses_before_an_earlier_links_headroom`
and
`m5_pr12_battery::an_earlier_links_resolution_refuses_before_a_later_links_uncovered_pair`.

## What is not decided

Whether a band's frame is decided in the arm, or rides the record as
numbers to the post-battery mint as the spine and the trims do. The
second puts every predicate ahead of it.

**2026-12-24, tracker clean-up.** Banded P4, cost M: the order of refusals, with no request known to get the wrong name.
