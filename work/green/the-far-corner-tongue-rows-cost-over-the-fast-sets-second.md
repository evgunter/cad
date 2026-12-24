---
id: the-far-corner-tongue-rows-cost-over-the-fast-sets-second
kind: issue
title: Two tongue_rows tests cost over the fast set's one second, so closure is red on every PR that runs topo
status: open
opened: 2026-12-23
---


`topo` `tongue_rows::{at_f64,at_interval}::rows::the_far_corner_a_band_short_is_refused_and_a_band_past_is_embedded` pass, and cost more than the 1.0 s a fast-set test may. `check-fast-set-times` in the closure job, 2026-12-24, scaled seconds:

| PR branch | `at_f64` | `at_interval` |
| --- | --- | --- |
| `boxfinish/an-unread-contact-is-logged` | 1.166 | 1.194 |
| `ciw/predicate-is-a-token` | 1.172 | 1.199 |
| `importgate/curved-rings` | 1.281 | 1.315 |

None of the three edits the tests. What made them slower was not looked for. The closure job is outside `gate ok`, so it blocks nothing.

**What done is.** The two run under the bar, or are in the slow set of `.config/nextest.toml` with their cost.
