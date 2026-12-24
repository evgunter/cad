---
id: main-red-eight-corpus-documents-persisted-text-moved-off-its-pins
kind: issue
title: Main red: eight corpus documents' persisted text moved off its pins by fdd10942
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`perf2_name_keying_differential::every_corpus_documents_names_read_back_and_its_persisted_text_is_pinned` (`crates/editor-core/tests/perf2_name_keying_differential.rs`, slow set) is red on main at `fdd109429f`. The digests of 8 of the 35 documents moved: kitchen_sink, die_pips, die_tool, die_composed, die_composed_tour, pin_in_bore, axis_projection, revolves_on_one_axis. The other half of the row holds: each file round-trips, and each name reads back.

Found by the unit `doors/one-member-of-a-listed-family` (PR 10573), which reads the same 35 digests with its change and without it, each built in a target directory of its own.

Not bisected. Whoever's merge moved the text judges whether the new text is right, and re-pins. `main-red-eighteen-corpus-documents-placed-bits-and-persisted-text-moved-after-8d4547cd` is the same row, moved earlier.

**A lead, not checked:** PR 10323 (merge `40ab61d245`, in `fdd109429f`) writes a revolve's axis as a line of its profile, and `work/ux/main-red-kitchen-sinks-seat-digest-moved-again-on-2026-12-24.md` shows that it moved `kitchen_sink`'s seat digest. A profile that holds one more line is saved as other text.
