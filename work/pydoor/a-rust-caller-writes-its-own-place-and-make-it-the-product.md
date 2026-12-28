---
id: a-rust-caller-writes-its-own-place-and-make-it-the-product
kind: issue
title: A document's body is made its product by three edits, and every tour scene carries helpers for them
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `demos/tour/src/world.rs` is some 290 lines that any Rust author would write again: `place_in_world`, `set_product`, `replace_product` (which deletes the old assemble by hand), `slides`, `turn`, `in_its_space`. The document scenes whose product is one body end on the first two (`bracket`, `clevis`, `ring`, `diefillet`, `plate`, `checks`).

Wanted: one façade door that stands a body in the world and makes it the document's product. Neighbour: `rust-document-authoring-has-no-profile-frame-or-insert-sugar`.

- 2026-12-26 (DEMOS): the tour's one spelling is now `product_in_world` in `demos/tour/src/world.rs`: on an open `Recording`, it inserts the copy where the body stands and sets it as the product. `with_product` does the same to a finished document. The door wanted here is that function, on `Recording`. `place_in_world` and `set_product` stay until the scenes that call them have moved to `Recording`.
