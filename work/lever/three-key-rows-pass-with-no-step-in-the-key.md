---
id: three-key-rows-pass-with-no-step-in-the-key
kind: issue
title: Three rows on a profile's key pass with no step in the key
status: closed
opened: 2026-12-26
closed: 2027-01-02
---


`crates/editor-core/tests/switch_program_key.rs` compares profiles
authored apart, and says that their keys differ because the programs do.
The steps' minted ids are in the key too (`eval/mod.rs`, *The steps'
minted ids*), and two documents authored apart mint them from different
edits, so their keys differ whatever the programs are.

With `feed_step` dropped from the key, three rows still pass:

- `verb_tags_are_structure`;
- `loop_structure_never_aliases_data`;
- `step_structure_moves_the_key`.

`resolved_values_feed_the_key` and `a_written_coordinate_keys_the_profile`
fail there, as they should: they move one number of one document.

**What closes it**: rows that hold the ids still, at the hasher as
`eval::tag_vocabulary_tests` does, or through a program given its ids.
Each is to be seen to fail with the feed it names dropped.

## Closed (2027-01-02)

The rows hold the step ids still, by setting one document's program with
`DocEdit::SetProgram`. Each was seen to fail with its input dropped from
the key. `verb_tags_are_structure` went: `step_structure_moves_the_key`
now compares two verbs on equal numbers, end to end.
