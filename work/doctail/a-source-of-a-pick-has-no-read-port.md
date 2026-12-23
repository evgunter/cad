---
id: a-source-of-a-pick-has-no-read-port
kind: issue
title: A source of a pick has no port in Doc::source_ports, so Evaluation::read_port answers none for it, as for the pick: is that what its readers want?
status: open
opened: 2026-12-06
priority: P3
cost: M
---



Found as a disclosed blind spot of the one-walk unit (PR 8456), and
scheduled here by its review.

`crates/editor-core/src/doc.rs`, `Doc::source_ports`: a source whose
body read (through `through_sources`) is a pick answers
`defined_by(pick) = None`, so it gets no port, and
`Evaluation::read_port` (`crates/editor-core/src/eval/mod.rs`) answers
`None` for it. A pick itself has no port there either: it reads a piece
of a copy, whose names are the piece's table, not the placement's
output's. So the source answers as the pick it reads, which may be
right.

Not this defect: `Doc::read_ports` (fixed in PR 8456) answers a source
of a pick the copy's placement, which is what its reader's keys and
schedule need; `read_port` is the name-table holder a resolution reads.

**Owed:** the readers of `read_port` (`resolve/mod.rs`'s losses and
sites, `names/select.rs`, `coincide/replay.rs`) asked of a source of a
pick: does any want the copy's port where it gets none? A row for the
one that does, or the sentence at `source_ports` saying a source of a
pick answers as the pick.
