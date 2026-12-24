---
id: python-slot-words-stop-short-of-a-step-index
kind: issue
title: A Python slot is one word, so slots with an index or a step (profile, member, section, index) cannot be written
status: open
opened: 2026-09-30
priority: P3
cost: M
---


Found by the EDIT placement unit's fix pass (PR 3497).

## What

A slot crosses the Python boundary as a word (`crates/pncad-py/src/tags.rs`,
`slot_id_tag`; read back by `crates/pncad-py/src/slot_word.rs`,
`slot_from_word`). The tag is a `&'static str`, so two slot families stop
one level short of their address:

- `placement_step` — `SlotId::PlacementStep { step, arg }`, a component of
  a transform's placement past its first step. The step index is a
  `usize`.
- `profile` — `SlotId::Profile { loop_, step, arg }`, one expression of a
  profile program.

`slot_from_text` (`crates/pncad-py/src/py/doc.rs`) refuses both words in
their own sentence. The kernel edits both at their slots
(`DocEdit::SetParam`, through the edit log too), so Python can read such a
refusal's `slot` word and cannot write back at the address it names. A
parameter-driven later step is authorable (an `Expr.param` in the step at
`Node.transform_by`), but its literal cannot be retyped at the slot the way
step 0's can (`translation_x`, `rotation_angle`).

## Repair shape

Carry the integers beside the word rather than inside it: a door that takes
`(word, step)` for `placement_step` and `(word, loop, step, role)` for
`profile`, with the read-back rows and the tag inventory moving with it.
One design for both words.

- 2026-11-03 — moved from LIB to PYDOOR by `git mv` when LIB closed, id and body unchanged (LIB had three P1 rows left behind 124 closed ones; its library-door rows went to PYDOOR, opened for them, and its tag, stub, census and projection rows to BIND; Ev, in chat).

## Merged from `python-set-param-reaches-no-list-member` (2026-12-24)

`SlotId::Operand(Member(i))` and `Section(i)`: Rust's `SetParam` re-points one member of a union or one section of a loft, and Python's `set_param` refuses the words `member` and `section`, so only `set_members` moves one, by rewriting the list. The refusal payload already carries `index` for these. Either `set_param` takes the index beside the word, or the Rust door stops offering a single-entry write.

## Merged from `python-cannot-re-point-an-indexed-reads-index` (2026-12-24)

`SlotId::Index { seat, k }`: an indexed read's index is a `Count` slot that the ordinary door writes in Rust. Python has no word that says which seat's index is meant, so re-pointing one means re-authoring the read. The spelling needs the seat and the position.

## Where it stands (2026-12-24, tracker clean-up)

`placement_step` went with `Node.transform`. The words that stop short today are `profile`, `member`, `section` and `index`. One structured slot argument (the word with its integers) covers them.
