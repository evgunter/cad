---
id: sentence-labels-is-a-second-meaning-of-label
kind: issue
title: sentence::Labels and Labelled, the McReport's advisory label and a check's honesty label are other meanings of 'label'
status: closed
opened: 2026-10-01
closed: 2026-12-24
priority: P4
cost: E
---

`editor_core::sentence::Labels` and `Labelled` (`crates/editor-core/src/sentence.rs`) name whether a refusal is rendered with its STAGE words (`product:`, `persist:`) — "labels" in the sense of a sentence's prefixes. Since PR 3713, `Label` is a node's (and a face's) human text, and the node-label row asked that "label" mean one thing (it renamed Python's `Doc(label=...)` identity seed to `seed` for that reason). These two types are one other meaning; the Python surface carries two more in prose, both in `crates/pncad-py/pncad.pyi`: the McReport's "advisory label" (`McReport`'s `__str__` docstring, ~line 3056, and the ADVISORY paragraph after it) and a check's "honesty label" (`Certainty`, ~line 6288, and `Check.certainty`'s docstring). A rename of the types (`Prefixes`/`Prefixed`, or `Staging`) is mechanical across the 13 call sites that name them; the two prose uses want another word ("advisory tag", "honesty grade").

Moved from WIRETAIL to REFS on 2026-11-20, by `git mv`, when WIRETAIL merged into REFS: WIRETAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one REFS carries.

## Closed (2026-12-24, tracker clean-up): not wanted

Two types internal to `sentence.rs` share a word with the user's label. No sentence or API conflates them.
