---
id: a-speaker-is-told-where-a-name-is-read-and-nothing-asks
kind: issue
title: A speaker is told where a name was read, and nothing in the words asks
status: open
opened: 2026-12-26
priority: P3
---

Left by PR 11250. A name says which of its levels are a part's, by the
instance's mark (`crates/editor-core/src/names/README.md`, N1), so the words
no longer turn on where the name was read.

`SiteSpeaker` (`crates/editor-core/src/spoken.rs`) still holds a `Site`, which
is written and handed on and never read for a word, and a sentence still has to
say a place before it can say a name: `Speaker::{at, through, here, unread,
minted}`, `SiteSpeaker::nested`, `Speaker::about`'s enclosing site, and
`HoldsNodes::site_of` with `NodeFact::Site`, which a kept value records for it.

**Wanted:** `Speaker::name`, and the rest gone. It is mechanical, over some 350
call sites in `editor-core`, `viewer` and `pncad-py`, and changes no sentence.
Whether each of those callers relied on the place for anything but whose a name
is was not checked.
