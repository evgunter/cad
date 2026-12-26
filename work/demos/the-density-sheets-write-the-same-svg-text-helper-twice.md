---
id: the-density-sheets-write-the-same-svg-text-helper-twice
kind: issue
title: mcchain.rs and mcplate.rs each define the same esc and text, and uvdump.rs a third escape
status: closed
opened: 2026-12-26
priority: P4
cost: E
closed: 2026-12-26
branch: demos/small-scenes
---


- `esc` and `text` are the same functions, character for character, in
  `demos/tour/src/mcchain.rs` and `demos/tour/src/mcplate.rs`.
- `demos/tour/src/uvdump.rs`, `escape`, does what `esc` does and also
  escapes `>`.
- The two `Panel`s are not copies: `mcchain`'s has a centre and a size of
  its own, and `mcplate`'s has neither.

`mcchain`'s module doc ("Why a second sheet module rather than one
generalised drawing") says that the copies were kept so that no edit to
one sheet's layout can move the other's committed bytes. That holds for
layout, and not for escaping a string or writing one `<text>` element. A
small shared module would hold `esc` and `text`. The SVGs should come out
the same, byte for byte, and `uvdump`'s too unless a label has a `>`.

## Closed

`demos/tour/src/svg.rs` holds `escape` and `text`. The one `escape` is `uvdump`'s, which escapes `>` too: no text on either density sheet has one.
