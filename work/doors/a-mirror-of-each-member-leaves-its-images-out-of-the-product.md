---
id: a-mirror-of-each-member-leaves-its-images-out-of-the-product
kind: issue
title: A mirror of each member leaves its images outside the product, where a plain mirror's stands in it
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the review of PR 10530. A list in the product shows the family `P`.

- **Mirror each member** makes one image for each member (`DocSession::each_member`, `crates/viewer/src/session.rs`). They are drawn outside the product, and `P` stays in it alone.
- **A plain mirror** writes `body ∪ image`, which takes the body's place, so the symmetric part is in the product.

**Closes when** the two answer alike: each member united with its image, the unions in the members' places. That changes what the gesture makes, so say in the PR what was picked.
