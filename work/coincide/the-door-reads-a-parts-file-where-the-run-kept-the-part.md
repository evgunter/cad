---
id: the-door-reads-a-parts-file-where-the-run-kept-the-part
kind: issue
title: After a part's file is written over, the coincidence door reads the file while the picture keeps the version pinned
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found building `ux/door-cone`, by reading; not run.

`DoorJob` is handed the evaluation's own resolver (`crates/editor-core/src/checks.rs:1609`, `ev.resolver().cloned()`). The replay starts from nothing, so it resolves each part from the files as they are when the job runs. The evaluation beside it may hold the part from its prior, under the version the document pins (`crates/editor-core/IDENTITY.md` DI2).

So once a part's file has been written over and no store holds the pin, an at-rest row between two placed copies of parts that the door proved before reads unproven, while the picture is unchanged.

`Evaluation::parts_as_read` answers this for the certify job: a resolver over the documents the run read.

Done when the door's job takes the parts its report's evaluation read, with a row that writes a part's file over between two landings and finds the same findings.
