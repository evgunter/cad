---
id: main-red-the-viewers-lists-page-links-to-a-door-that-was-renamed
kind: issue
title: main red: the doc gate rejects crates/viewer/src/lists.rs, whose header links to product, renamed of_the_product
status: open
opened: 2026-12-24
priority: P1
---


`scripts/doc-gate.sh --workspace-pass` fails on main:

> error: unresolved link to `product`, crates/viewer/src/lists.rs:6:21

`3012a2fcd5d` renamed the function to `of_the_product` and left the link in
the module's header. Found at `8bc90969efe`; `ab61ac56cf` has the same line.

Done when the link names the door and the workspace pass is green.
