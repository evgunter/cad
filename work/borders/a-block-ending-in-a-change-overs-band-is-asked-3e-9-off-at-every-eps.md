---
id: a-block-ending-in-a-change-overs-band-is-asked-3e-9-off-at-every-eps
kind: issue
title: A block ending in a change-over's band is asked 3e-9 off at every ε, so it refuses at 1e-9 alone
status: open
opened: 2026-12-30
priority: P2
cost: E
---


`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`,
`a_block_that_ends_in_the_band_of_a_change_over_refuses_in_every_order`, has been
red at 1e-6 and at the least ε since **BORDERS PR 11337** (merge `da0f18dcb8c`)
added it. It is red the same way on main `286141ec3fb` (2026-12-30):

```
0.999999997 [0, 1, 2]: None
```

The row ends its block at `1 ± 3e-9` at every ε and asks every order to refuse
"inside the ambiguity band". That offset is in the band only at the default ε
of 1e-9. At 1e-6 it is under the band's zero, and at 1.37e-12 it is far past
the band's far edge. In both cases no order refuses, and that is the answer the
geometry gives. The row passes at 1e-9.

GREEN (lane C, round 17) pinned it at 1e-6 and the least ε on that stop.

## Done when

The row asks its offset in ε (a few ε either side of the change-over), so that it
is in the band at every row, and the pin comes off.
