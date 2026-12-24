---
id: main-red-the-scope-census-counts-five-in-topos-region-rs-pinned-at-four
kind: issue
title: main red: the system-libm scope census counts five scopes in topo's region.rs, pinned at four
status: open
opened: 2026-12-24
priority: P2
cost: E
---


`scripts/gates/system-libm-calls.sh` fails on main at `918a0c53d2`:
`crates/topo/src/region.rs` holds 5 allow or expect scopes of
`clippy::disallowed_methods`, and `scripts/gates/system-libm-scopes.counts`
pins 4. Met while merging main into PR 10499, which does not touch the file.
Not traced to the commit that added the fifth.

The fix is the count, once somebody has read that the new scope hides no
system-libm call.
