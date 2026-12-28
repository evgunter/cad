---
id: main-red-the-decision-reads-profile-sees-no-read-of-the-plate
kind: issue
title: Main red (slow set): decide_6's profile row reads the plate at its nominal and the instrument sees no order read
status: open
opened: 2026-12-24
priority: P2
cost: E
---

`crates/editor-core/tests/decide_6_read_cost_interval.rs:212`,
`decide_6_the_profile_decides_nothing`, fails at the default ε:

> the instrument saw the plate's reads: read: select 0 order 0

The row asserts `read.order > 0` as the witness that the profile ran, and
its doc says which read that was: one `atan` the decision path asks about.
The split with and without the profile still agrees.

Read on a clean worktree of main at `3a06d87f9`. It passed in the
scheduled nightly of 2026-12-23 (run 51255719130, head `d35fffba5`), so a
merge between the two took the plate's last such read away. Which one is
not traced.

Done when that merge is named, and the row's witness is a document whose
decisions still ask an order read, or the row says why there is none.
