---
id: a-mint-log-grows-with-every-letter-that-was-ever-written
kind: issue
title: A document's mint log grows with every letter that was ever written
status: open
opened: 2027-01-02
---

A document's mint log (`crates/editor-core/src/mint.rs`, `Mint`) lists
every id that the document ever drew, and each saved version and each
undo state carries the whole of it. A text is the first thing that draws
ids in bulk, one for each letter written, and an id stays in the log when
its letter goes.

Measured by the review of PR 12429, as canonical bytes:

| what was written | size |
|---|---|
| a text of 200 letters, all rewritten 50 times | 341 kB |
| 200 letters typed one at a time | 22 kB |

**What a reader of the log needs of an id whose letter is gone:**

- its place, since the next id's ordinal is the length of the log, and no
  id may be drawn twice;
- its kind and digest only where something still names it: a face's name
  that an author holds after its letter went (`names/README.md`, N1). A
  load asks of each id that stands in a text that the log has it as a
  character's (`Mint::has_char`).

So a run of ids that nothing names could be a count. That changes what a
document's canonical bytes are, and with them its pin, so it is to be
decided before documents that hold texts are many.

## Done when

The size of a document's canonical bytes does not grow with the letters
that it no longer has, or the reason to leave it so is written here with
the sizes that a real document reached.
