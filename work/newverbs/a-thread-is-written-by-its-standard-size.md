---
id: a-thread-is-written-by-its-standard-size
kind: unit
title: "M6" threads a hole or a shank in one call, from a table that the document carries
status: parked
opened: 2026-12-24
parent: a-thread-cannot-be-authored
priority: P0
cost: H
blocked_on: [a-screw-wall-cut-square-keeps-its-screw, a-document-and-python-sweep-along-a-screw]
---

The call takes a cylindrical face, "M6" or "M6 x 1" and a length, and writes
the tap or the die, its mates, the subtraction, and an assertion that the
face's diameter suits the thread (`crates/sweep/README.md` `[sweep.screw]`).
"M6" refers to a row of a table of threads that is a value in the document.
Reading that table from another document (`docs/DESIGN.md`
`[variables.elsewhere]`) comes with
`a-document-reads-a-font-from-another-document-that-it-pins`. The clearance
is a letter of the standard or a written length.

**Review: single, full; letter H.**
