---
id: the-door-reads-a-parts-file-where-the-run-kept-the-part
kind: issue
title: After a part's file is written over, the coincidence door reads the file while the picture keeps the version pinned
status: closed
closed: 2026-12-23
opened: 2026-12-23
priority: P3
cost: E
branch: ux/door-cone
pr: 9873
---

Found building `ux/door-cone`, by reading; not run.

`DoorJob` is handed the evaluation's own resolver (`crates/editor-core/src/checks.rs:1609`, `ev.resolver().cloned()`). The replay starts from nothing, so it resolves each part from the files as they are when the job runs. The evaluation beside it may hold the part from its prior, under the version the document pins (`crates/editor-core/IDENTITY.md` DI2).

So once a part's file has been written over and no store holds the pin, an at-rest row between two placed copies of parts that the door proved before reads unproven, while the picture is unchanged.

`Evaluation::parts_as_read` answers this for the certify job: a resolver over the documents the run read.

Done when the door's job takes the parts its report's evaluation read, with a row that writes a part's file over between two landings and finds the same findings.

## Closed (2026-12-23, UX's certify-cone lane)

Landed in PR 9873. The review ran it and it happens: all five findings of two flush copies went from `Numeric` and `Budget` to `Refused` beside an unchanged picture. `DoorJob` and Python's `Evaluation.coincidences`, the door's two callers, now take `Evaluation::parts_as_read`. No caller of `Evaluation::resolver` is left but `parts_as_read` itself. Pinned by `door_reads_review::a_parts_file_written_over_leaves_the_findings` and, in Python, `test_the_coincidence_door_reads_the_parts_the_run_read`.
