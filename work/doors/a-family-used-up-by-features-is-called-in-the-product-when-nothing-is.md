---
id: a-family-used-up-by-features-is-called-in-the-product-when-nothing-is
kind: issue
title: A family that features have used up is refused as in the product already, when the product shows nothing of it
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11262
priority: P1
cost: E
---

Measured on main (`1e6f812258`). A pattern, a shell of each member, and an empty product: "Add to the product" on the pattern is grey, and says that the pattern is in the product already. The same with a placed group that lists the pattern and is not in the product.

**Cause.** `Door::of` (`crates/viewer/src/session/product.rs`) asked whether a feature has each member, and not whether the product shows what it made.
