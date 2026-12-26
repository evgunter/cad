---
id: main-red-eight-corpus-documents-persisted-text-moved-with-a-revolves-axis
kind: issue
title: main red (slow set): the persisted text of eight corpus documents is off its pin since a revolve's axis became a line of its profile
status: closed
closed: 2026-12-25
pr: 11173
opened: 2026-12-24
priority: P1
---


`perf2_name_keying_differential::every_corpus_documents_names_read_back_and_its_persisted_text_is_pinned`
(`crates/editor-core/tests/perf2_name_keying_differential.rs:171`, slow set)
fails on main at `179116d2c9`: "the corpus's persisted text moved". Eight of
the 35 digests differ from the table in the file:

`axis_projection`, `die_composed`, `die_composed_tour`, `die_pips`, `die_tool`,
`kitchen_sink`, `pin_in_bore`, `revolves_on_one_axis`.

**Where it likely came in: PR 10323** (merge `40ab61d245`), whose
`7048f0be1a` changed how a revolve holds its axis. It re-recorded
`die_tool.pncad` and `die_composed_tour.pncad` and changed the source of
`revolves_on_one_axis`, and it did not touch this table. The test was not run
on the two sides of that merge, so this is read off the diff.

If that is the cause, the new text is the intended one and the table wants a
re-bless, after a look that each of the eight moved in its axis alone. The PR
gate did not see it because the test is in the slow set and the diff does not
name it: `a-diff-that-moves-corpus-ids-runs-none-of-the-slow-set-id-pins`
(CIW) is that gap.

Found by the review of PR 10553, on a branch where the same eight fail.

## Closed (GREEN, lane C, 2026-12-25, PR 11173)

Settled on main by UX PR 10749 (merge `99fa1da82cb`, commit `bd28810d26e`): it re-pins the
eight documents' persisted text, names and placements for the revolve's axis line of PR 10323,
and judges `kitchen_sink`'s body against its closed forms. The row passes on main `9553aac6b8c`,
local, and in nightly 51731502766 (main `977a256b55`).
