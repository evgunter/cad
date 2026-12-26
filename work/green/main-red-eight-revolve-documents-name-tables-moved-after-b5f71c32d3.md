---
id: main-red-eight-revolve-documents-name-tables-moved-after-b5f71c32d3
kind: issue
title: Main red: lib_g16_corpus_name_digests reads eight corpus documents with a revolve at new name tables since the nightly of 2026-12-24 (b5f71c32d3)
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: E
---


Found by LOFTMATCH (PR 10577), running the row on `loftmatch/point-rim`,
which holds main at `04acfa5981`.

## The finding

`editor-core::all lib_g16_corpus_name_digests::every_corpus_documents_name_tables_are_golden`
is in the slow set, so no PR run asks it. It passes on the nightly of
2026-12-24 (run 51517239357, main `b5f71c32d3`), and reads eight rows new
here:

| document | pinned | read |
| --- | --- | --- |
| `kitchen_sink` | `0x1a5debaa269a544b` | `0xb20341dc8cf56f45` |
| `die_pips` | `0x12e9579484bded0f` | `0xe22327fa5c8eadf1` |
| `die_tool` | `0x37d3cb415ee63ff6` | `0xc28dc5c06e426a7c` |
| `die_composed` | `0xdfdcbea055159d9d` | `0x2d6baef30a008fea` |
| `die_composed_tour` | `0x41726d4e2a284da9` | `0x681043b1dc1f51e4` |
| `pin_in_bore` | `0x608f7fa16579fe28` | `0x7dc9d7c04b60214b` |
| `axis_projection` | `0x6b49b2843959b06d` | `0xfd24fadf9ce850f5` |
| `revolves_on_one_axis` | `0x22ae7f88d671b250` | `0x9ab209fbc3ee0b84` |

None of them has a loft's name in its tables, and the branch's change to
a loft wall's name (`LoftRim`) moves none of them: a digest taken with
that change undone reads the same eight values, and reads `loft_prism`,
the one row the branch re-takes, at its old pin.

## Suspected cause, not run

PR 10323, "A revolve's axis is a line of its profile" (merge
`40ab61d245`), which is after the nightly's commit. It changes the recipe
of a document that revolves (`corpus/die_pips.rs`, `die_tool.rs`,
`revolves_on_one_axis.rs`, the saved `die_composed_tour.pncad`), and the
digest spells a node by its place in the evaluation order. That merge itself was not run.

## Run on main itself

Probe 51588229113, main `51e4a234fb`, default eps, reads the same eight
values, and two more slow-set rows red that passed on the same nightly:

- `perf2_name_keying_differential::every_corpus_documents_names_read_back_and_its_persisted_text_is_pinned`:
  the persisted text of documents that revolve moved. Its log holds the
  fresh table.
- `name_words_corpus::every_corpus_name_reads_apart_and_forwards_within_the_refusal_budget`:
  the words digest reads `0x0c8a91b60e8481ce` against the pin
  `0xe293d043f0cf4bfd`.

## What would settle it

Compare one document's names before and after the merge. If they differ
only in the places of nodes, re-take the eight pins, and the other two
rows with them.

## Closed (2026-12-25)

`bd28810d26` re-took the rows that a revolve's own line moved, which is
the cause suspected above. Run on `loftmatch/point-rim` with main at
`ec1128c116`: the eight documents, the persisted text and the words digest
all read at main's pins.
