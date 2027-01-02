---
id: an-inline-maps-every-step-of-a-picks-path-though-only-the-first-is-its-parts
kind: issue
title: an inline maps every step of a pick's path into the document, though only the first is an id of the part, so a later step that meets one strands the pick
status: closed
opened: 2026-12-25
priority: P2
closed: 2026-12-29
---

Found by the second review of PR 10961, by reading. It is main's, and loud.

A pick's path (`VarDef::Pick { placement, of }`) crosses one part per nested
assembly: its first step is a read of the picked part, and each later one a read
of a part inside. An inline maps the path with `host_path`
(`crates/editor-core/src/refactor.rs`), which sends **every** step through
`read_map`, the reads of the part that is spliced in. Two documents whose first
edits are alike mint one id, so a later step can be an id that the spliced part
minted too. It is then sent to the host's read of that, which the inner part
does not hold, and the pick refuses with `NoSuchPiece`.

**Wanted:** the first step alone is mapped, and the rest stay as the parts below
spell them.

Not the same as
`work/refs/an-inline-of-an-instance-that-a-pick-names-as-a-piece-strands-the-pick.md`,
where the first step names the instance that goes.

**Closed by PR 11250.** The path is walked in the part that is spliced in, by
the walk that the edit door makes of a pick (`edit::own_steps`): a step is
mapped while it names a piece of that document's own `⊔`, and each past an
instance is kept. `split` maps its paths by the same walk.
