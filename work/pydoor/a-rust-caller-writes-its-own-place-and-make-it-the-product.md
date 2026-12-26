---
id: a-rust-caller-writes-its-own-place-and-make-it-the-product
kind: issue
title: A document's body is made its product by three edits, and every tour scene carries helpers for them
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `demos/tour/src/world.rs` is some 290 lines that any Rust author would write again: `place_in_world`, `set_product`, `replace_product` (which deletes the old assemble by hand), `slides`, `turn`, `in_its_space`. Every document scene ends on the first two (`bracket`, `clevis`, `ring`, `diefillet`, `plate`, `checks`).

Wanted: one façade door that stands a body in the world and makes it the document's product. Neighbour: `rust-document-authoring-has-no-profile-frame-or-insert-sugar`.
