---
id: a-family-outside-the-world-and-its-copy-in-one-product-lose-an-entry
kind: issue
title: A product that lists a family outside the world and that family's world copy loses an entry, or lists a row twice, when it is brought into the world
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found by the delta review of PR 11073, by reading; documents written by hand only. A family `C` outside the world and `W`, its copy in the world, both in the product: `[…C[1], …W less W[0]]` loses its second entry, and `[…W, …C[1]]` lists row 1 twice.

**Cause.** `write_door` (`crates/viewer/src/session/product.rs`, the loop after "One entry of the copy") gives each replaced entry the copy's own row or member, and does not ask whether another entry of the copy holds it.

**Closes when** the product holds each body once after it, with a row for both lists, by volume.
