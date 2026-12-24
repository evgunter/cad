---
id: a-face-whose-both-shared-run-the-carrier-signs-is-still-typed-stuck-by-unsigned-against
kind: issue
title: A face whose both-shared run the partner's carrier signs is still typed stuck at that corner by unsigned_against, which can refuse at once a pair a smaller cell would part
status: review
pr: 10174
branch: embedgate/shared-run-not-stuck
opened: 2026-12-16
priority: P1
cost: C
refs: [a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run]
---

## Finding

From `embedchart/fat-bar`'s review (PR 9443, reviewer B's MINOR-2).
`injective.rs`'s `unsigned_against` types a face stuck at a corner of
two shared arcs (`OnShared::Both`) unless the corner is read as one conic
or is straight in the chart. Since PR 9443, the partner's carrier signs a
run through such a corner where the face's presentation carries the next
arc's own image (`Curved::next`) and the carrier vanishes along it
(`Curved::run_zero`). `unsigned_against` does not ask that, so a pair
whose two faces are stuck together there (`stuck_together`) is refused at
once rather than split. A smaller cell might part it.

It is fail-closed: the worst case is a false refusal, never a false
certificate. In the fat corner bar, the pairs PR 9443 turns are not stuck
together, because the torus is `Local` there and not `Structural`. PR 9443
corrects the doc and leaves the code.

**Two valid bodies refuse this way**, found once the at-rest gate asked the
question of every solid: `sweep`'s
`sheets_part_on_slanted_rims::two_slanted_rims_tangent_on_the_ruling_build_at_their_touch`
and `::the_bodies_at_the_slanted_rims_touch_read_right_point_by_point`. A rod
stands inside a wider one, tangent to it along a ruling, and one slanted plane
cuts both. The cap between the two rims narrows to the touch from both sides,
so no presentation reads it there (`Structural`). The outer wall holds the
touch as the corner of its two shared rim arcs, one run, which the cap's plane
signs. Typed stuck, it was refused with the cap at the root.

## Fix

`unsigned_against` exempts a corner read as one run (`Reading::Run`) where both
arcs have an image a carrier is read along (`signs_run`) and the carrier arm
reads the pair by the partner's carrier (its guard in `first_order`). Nothing
is certified by it: the pair is left to that arm, which signs the run or does
not.

## What is left on the gate

This alone turns neither test green on `embedgate/gate`. With it, on
`4fc26d2e47`, the cap and the outer wall pass and both tests stop at the body's
two walls at the same touch: the tied-vertex arm reads no rim run on along a
second arc
(`embedgate/the-tied-vertex-arm-reads-no-rim-run-on-along-a-second-arc` on
`embedgate/tangent-at-a-vertex`).

**`sweep`'s
`a_wall_beside_a_pinched_cap::the_cap_between_two_tangent_rims_and_its_wall_are_embedded`
is red on the gate until that is fixed.** It asks the cap and its walls alone,
but it builds the body by a union, and the gate refuses the body. It passes on
main, whose at-rest gate does not ask.
