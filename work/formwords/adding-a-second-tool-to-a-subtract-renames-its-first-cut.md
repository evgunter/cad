---
id: adding-a-second-tool-to-a-subtract-renames-its-first-cut
kind: issue
title: Adding a second tool to a subtract renames the entities its first cut made
status: closed
opened: 2026-11-23
priority: P2
cost: M
branch: formwords/one-subtract-naming
closed: 2026-12-06
pr: 8420
---

Found by the delta review of PR 7426 (a subtract's tool is a `Bodies`
seat).

## What happens

`wire_subtract` (`crates/editor-core/src/eval/wire.rs:3621`) lowers a
subtract by how many tools it has. With one tool it is one pair run
(`subtract_from`, `wire.rs:3705`), named the way a pair boolean is
named. With two or more it is the n-ary fold the union's members take
(`combine_members` → `fold_members`), named by the union's end pass
(`names::name_union`, `crates/editor-core/src/names/emit_union.rs:261`).
These are two naming schemes. So when an author adds a second tool to a
subtract that had one, the names of the entities the first cut made
change shape, even though that cut's geometry is the same. A selection
that read a face of the first hole by name then reads a name the node no
longer publishes.

## What would close it

One naming for a subtract whatever its tool count. Either name a lone
tool the way the fold names its tools, or have the fold name its body
kept and each tool's faces the way the pair run does. Then, for every
entity the first cut made, adding a tool keeps its name. A row: the plate
minus tool `t0`, then the same node with `[t0, t1]` where `t1` is
disjoint from `t0`; every name of a face of `t0`'s hole resolves alike in
both.

## What was found

On main at `c7fa0a7c54a` the two lowerings already name alike. The fold's
end pass and the pair emitter apply one rule
(`crates/editor-core/src/names/README.md`, "The rule is one for the
union, the intersect and the subtract"), and both key each operand's
entities by its read (`RoleSeg::From`). A probe over fifteen first cuts
found no name that the one-tool cut publishes and the two-tool cut
(either order) lacks. The cuts were a hole, a slot, a blind pocket, a
notch, a flush side, a flush top, a corner, a step, four bores (through,
blind, split circle, across the plate's edge), a `⊔` `from`, and a
U-shaped `from` cut through and blind. A sixteenth, a tangent bore,
refuses at one tool and at two alike, so it says nothing about naming.
Neither route was needed. The row
`a_subtract_cuts_by_every_tool::adding_or_dropping_a_disjoint_tool_keeps_the_other_cuts_names`
holds the claim in both directions over five first cuts. A
sentence on `wire_subtract` (`crates/editor-core/src/eval/wire.rs`)
states the invariant.
