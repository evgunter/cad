---
id: main-red-two-wedges-round-a-boxed-hole-do-not-extrude-at-the-tightest-eps
kind: issue
title: Main red (ε 1e-12): two wedges round a boxed hole, the fixture's brick does not extrude over a box as wide as the zero
status: closed
opened: 2026-12-24
closed: 2026-12-24
---


`crates/sweep/tests/two_wedges_glued_round_a_hole_keep_one_ringed_face.rs:122`,
the row `two_wedges_round_a_boxed_hole_merge_to_one_ringed_face_at_interval`,
fails at ε 1e-12 before it reaches a Boolean. The fixture's own profile does
not extrude (`crates/sweep/src/test_support/keyed.rs:123`):

> DescriptionUncertified { edge: Minted, error: Escalated { check:
> EndpointEnd, sample: 8, .. } }, `carrier_endpoint_end` on
> `[0, 2.0000667788622195e-12]`, band 1e-12 to 1e-11

The brick's height is a box `[0.25, 0.25 + 1e-12]`, a fixed width. The
endpoint's enclosure is twice that wide, so it lies in the band wherever the
zero is under 2e-12. At the default ε it reads well inside the zero. The row
beside it, whose height is a point, passes.

Read in the nightly of 2026-12-24 (run 51517239357, at `b5f71c32d3`). It fails
with the same enclosure to the last digit at `6b0fa165f2` (PR 9946's merge,
run 51566356543) and at its first parent `a5138760ab` (run 51566373192), so
PR 9946 is not the cause. The row came with PR 9878 (`1b6a80641ab`). It
fails the same way there (run 51581088747), so it never passed at this ε.

Done when the row holds at ε 1e-12, by a box taken from the run's tolerance or
by a build that carries a box this wide.

**2026-12-24 (ONEROUND, `oneround/least-eps-rows`): done.** The box is
`min(1e-12, ε/1000)` wide, which is `1e-12` at the default ε. At the least
admitted ε, 1.37e-12, the row fails at widths from ε/8 to ε/32 (the brick, a
wedge's cut or a later step escalates between 1.37e-12 and 2.27e-12) and
passes at ε/64 and ε/1000.
