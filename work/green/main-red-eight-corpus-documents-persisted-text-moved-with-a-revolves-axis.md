---
id: main-red-eight-corpus-documents-persisted-text-moved-with-a-revolves-axis
kind: issue
title: main red (slow set): the persisted text of eight corpus documents is off its pin since a revolve's axis became a line of its profile
status: open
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

**The pins are green and the move is still unjudged.** Each of the eight
spells a cap, so the change that gave a cap's name its region
(`Cap(end, region)`) had to pin them anew, and pinned main's move with its
own. The same eight were off their pins in
`lib_g16_corpus_name_digests::every_corpus_documents_name_tables_are_golden`,
and `kitchen_sink` in `seat7_sweep_lowering` and `seat8_split_lowering`.
Main at `65cfdfa673` measures the values below, and so did the branch at
`48fc1c4245` with the region left out of the names:

| document | name tables |
|---|---|
| `kitchen_sink` | `0xb20341dc8cf56f45` (seat digest `0x89ae09e093aaea85`) |
| `die_pips` | `0xe22327fa5c8eadf1` |
| `die_tool` | `0xc28dc5c06e426a7c` |
| `die_composed` | `0x2d6baef30a008fea` |
| `die_composed_tour` | `0x681043b1dc1f51e4` |
| `pin_in_bore` | `0x7dc9d7c04b60214b` |
| `axis_projection` | `0xfd24fadf9ce850f5` |
| `revolves_on_one_axis` | `0x9ab209fbc3ee0b84` |

What is left is the look at whether each moved in its axis alone.
