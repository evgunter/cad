---
id: a-pick-of-a-pick-reaches-no-operation-its-reader-reads
kind: issue
title: A pick of a pick, and a selection of a pick, reach no operation: Doc::read_ports stops at defined_by of a placement that is itself a pick, so the reader's keys and schedule edge miss the copy its op reads
status: closed
opened: 2026-12-06
priority: P1
cost: M
closed: 2026-12-06
---



## What

Found by the one-walk unit (`work/boxfinish/a-nodes-op-and-its-keys-walk-its-reads-separately`):
with an op handed only the reads its node's list names
(`eval::wire::reads::View`), three rows read an operation no read of
their list reaches.

- `p2_split::a_named_inner_pick_only_the_cut_reads_goes_with_it`: a
  placement whose source is a pick of a pick (`P1[a]`). Measured at
  `eval::wire::reads::seen_reads`: `doc.read_ports(source) = []`,
  `doc.upstream_of(placement) = []`, `doc.pick_path(source)` names the
  outer copy. The op (`wire::reads_projected` → `pick_of` →
  `value_as(placement)`) reads the outer placement's carried pieces.
- `intent_s5_c_at_rest_check::a_gap_over_a_pick_of_the_piece_quiets_its_contact`
  and `::a_hosts_gap_over_picks_quiets_no_carried_finding`: a measure
  whose reference is a selection of a pick. `read_ports(selection) = []`;
  the op (`select_one` → `selection_table` → `value_as(placement)`)
  reads the placement.

## Cause

`Doc::push_read_ports` (`crates/editor-core/src/doc.rs`) answered a
pick by `defined_by(pick.placement)` and a selection whose body is no
source by `defined_by(select.body.read)`. Both are `None` where that
variable is itself a pick, though `Doc::operation_of` and
`Doc::pick_path` walk nested picks to the copy. So the reader's
upstream (`Doc::upstream_of`, built on `read_ports`) lacked the copy's
placement: its keys hashed nothing of the value its op read (a memo or
store hit could serve a result built over a stale copy), and the
schedule had no edge to it (the reader ran after the placement by id
order alone).

## Fix

`push_read_ports` reads a pick through `Doc::pick_path` (the copy its
outermost pick reads into) and a selection through its body read, by
its own recursion, as it already read a source; `Doc::operation_of`
takes its pick step through `pick_path` too, so the composition every
reader of a pick walks is the one `read_ports` walks. The readers
through a pick of a pick, or a selection of a pick, gain the placement
in their keys and their schedule edges.

## Closed

PR 8456 (2026-12-06), with the fix above. Rows in
`crates/editor-core/tests/a_pick_of_a_pick_reaches_the_copy_it_reads.rs`,
each red on main: a pick of a pick, and a selection of a pick, read
again when the piece moves (main served the prior's value), and a pick
of a pick's placement scheduled after its copy (main's parallel walk
ran it first and refused a missing input).
