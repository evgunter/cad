---
id: every-read-is-projected-per-operand-and-the-one-map-guard-sees-ports
kind: issue
title: run_op's per_operand is a hand-kept census, and with_replaced's one-map guard compares a member's place but not its port
status: open
opened: 2026-12-02
priority: P3
cost: M
refs: [a-one-body-node-reading-two-members-of-one-family-reaches-an-unreachable]
---


Found by 7938's delta review (the fix for
`a-one-body-node-reading-two-members-of-one-family-reaches-an-unreachable`).

**What.** `wire::run_op` projects a node's reads one of two ways
(`crates/editor-core/src/eval/wire.rs:405`, `per_operand`):
- A node in the `matches!` list projects read by read, or its body
  seat alone.
- Every other node projects all its reads into one map
  (`reads_projected` over `body_rows`).

The list is a census kept by hand. A node added later with a body seat
and a pose that reads another member of its body's family joins the
joint path silently. Two things can then happen:
- It panics at `with_replaced`'s `unreachable!`
  (`crates/editor-core/src/eval/wire.rs:4195`).
- It reads the wrong body without a sound.

The wrong body is possible because `with_replaced`'s guard compares
the replaced entries' operation and place (`index`) but not the port.
Two ports of one member (`above[0]`, `below[0]`) pass the guard, and
the later entry stands for both. Before 7938 that is how
`mirror(above[0], plane(below[0].Cap(Start)))` mirrored the lower half
(`binder_split_halves::a_mirror_of_one_members_upper_half_across_its_lower_halfs_cap_is_the_upper_half`).

**Owed.** Every node projects per operand, each seat against its own
map. That retires the list and the joint path, and the guard goes
with them (or, until then, it compares the port too). A row: a node
outside today's list that reads two ports of one member builds the
right body or refuses typed.
