---
id: space-reads-escape-the-edit-doors-cycle-check
kind: issue
title: check_acyclic walks Doc::upstream only, so a cycle through a space read is admitted while walk_readers and SpaceWalk assume none exists
status: closed
opened: 2026-12-06
priority: P2
cost: E
refs: [8567]
closed: 2026-12-24
---


Filed by the GRAPH orchestrator, from the design fork on PR 8567.
Two designers found it independently, by reading. Neither built it.

**Where.** `crates/editor-core/src/edit.rs` `check_acyclic` walks
`doc.upstream`. `upstream_of` reads `port_reaches` → `read_ports`,
which returns `None` for every space read (`space_definer`). So the
edit door checks no space read for a cycle.

**Why it matters.** The delete cascade (`walk_readers`) and the cut
follow `Doc::spaces_read`, and `SpaceWalk` assumes "a read cycle,
which no door admits".

**Candidate reachable cycle (unbuilt).**
1. Extrude E extrudes a free profile.
2. Placement P places a body into `E.space`.
3. E's profile is re-pointed to a profile drawn on P's copy.

Each step passes `check_acyclic`.

**Fix.** Build the example as a red test first. If it is reachable,
make the check walk `upstream ∪ spaces_read`. If it is not, say why in
`SpaceWalk`'s doc.

## Closed (2026-12-24, tracker clean-up): fixed

`edit::apply` ends every arm on `new.read_loop(edited, None, true)` and refuses `EditError::ReadsItsReader`; the load door asks `Doc::reader_cycle` (`persist/check.rs`). `draw_on_datum_doors_3::a_copy_retargeted_into_the_space_of_its_reader_is_refused` holds it.
