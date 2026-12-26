---
id: main-red-loft-prisms-persisted-text-moved-off-its-pin
kind: issue
title: Main red (slow set): loft_prism's persisted text moved off its pin
status: open
opened: 2026-12-25
---


`perf2_name_keying_differential::every_corpus_documents_names_read_back_and_its_persisted_text_is_pinned`
(`crates/editor-core/tests/perf2_name_keying_differential.rs`) is red on main
at `8b738377bc7`. Of its table only one document differs there:

| document | pinned | read |
|---|---|---|
| `loft_prism` | `0xfa174829a70971f4` | `0xe6d924ba47fd26ea` |

**The likely cause** is PR 10667 (`d2718ed27e3`), by which a document's loft
holds its match, so a saved loft has more text. Read from the history, not
bisected. PR 10860 reads the same value, and leaves the pin.

Done when the new text is read and judged right, and the pin follows it.
