---
id: a-name-through-a-non-json-serializer-recurses-once-per-level
kind: issue
title: names: a StableName given to a caller's own serializer, outside the JSON doors, recurses once per nesting level
status: open
opened: 2026-09-30
priority: P3
cost: E
---

A `StableName` writes and reads its JSON one nesting level at a time only
inside a JSON door (`names::nest::json_door`: `persist`'s doors,
`StableName::to_json` / `from_json`, the Python binding's name text). Outside
one, its serde impls are the derived form (`nest.rs`, `WireOut` / `WireIn`),
which serde can only walk recursively.

So a caller's own `serde_json::to_string(&name)`, or any other serializer, over
a name a few thousand levels deep overflows a small stack. No shipped door does
this. `meta::to_value`, the other route this row was filed over, has been
bounded since PR 3909 (`meta::MAX_NESTING`, `meta::MAX_PRODUCER_NESTING`).

**What would close it:** give the derived path a depth it refuses past, with a
row that puts a deep name through a plain `serde_json` serializer on the
smallest stack.
