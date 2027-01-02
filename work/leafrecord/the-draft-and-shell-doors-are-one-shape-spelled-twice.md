---
id: the-draft-and-shell-doors-are-one-shape-spelled-twice
kind: issue
title: ShellDoor and DraftDoor are one certified-door shape spelled twice, and a third certified verb would spell it again
status: open
opened: 2026-12-24
priority: P4
cost: E
---

Found by the review of PR 10322 (a draft as a document node), as style.

`crates/topo/src/props.rs` holds `ShellDoor` with `ShellDoorOf`, and
`DraftDoor` with `DraftDoorOf`. Each pair is one function pointer behind
one certified constructor, a hand-written `Clone` and `Copy`, a sealed
trait of one method, and that trait's two impls (the door, and `NoLane`
as an empty match). Only the function's arguments and result differ. A
third certified verb would write a third copy.

**What was considered there.** The struct, its `Clone` and `Copy` can be
one `Door<F>` over the pointer's type. The trait cannot go with it: a pass
that runs at every scalar has to call the door at `NoLane`, which has no
pointer, so one generic door needs a trait with the arguments as a tuple
and the result as a type, which exists only to be that. A macro that
writes the pair from a signature is the other way, and hides the seal from
a reader and from `wiring_rows`, which names each door's field.

**Done when** the two are one shape, or the row is closed because the
repetition is the cheaper of the two.
