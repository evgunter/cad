---
id: main-red-a-block-that-ends-in-the-band-of-a-change-over-builds-at-other-eps
kind: issue
title: Main red: a_block_that_ends_in_the_band_of_a_change_over_refuses_in_every_order holds at ε 1e-9 alone
status: open
opened: 2026-12-29
priority: P2
cost: E
---


`intent_dprime3_assemble_product_slot::a_block_that_ends_in_the_band_of_a_change_over_refuses_in_every_order`
(`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`, slow, landed with
PR 11337) ends its block at `1.0 - 3e-9` and `1.0 + 3e-9`. That is in the band at ε 1e-9.
At 1e-6 it is within the zero, and at 1.37e-12 it is past the escalation, so the cut is
decided and builds, and the row fails: "0.999999997 [0, 1, 2]: None". Run at the three ε on
`atrest/seats-that-share-a-rim` with main merged in, which touches nothing that the row
asks of; plain main was not run.

The cure is the row's: 3 ε of the run's own tolerance in place of `3e-9`.

## Done when

The row holds at each of the nightly's ε.
