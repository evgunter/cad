---
id: a-counted-use-beside-a-use-for-each-copy-counts-the-copies-twice
kind: issue
title: An assembly that states a counted use beside a use for each copy refuses as short of placements
status: open
priority: P3
opened: 2026-12-26
---

Found in the second review of PR 11529 (its NOTE 2).

`entities/said/uses.rs`, `matched`, adds the quantity of a
`QUANTIFIED_ASSEMBLY_COMPONENT_USAGE` to the part's other uses. A file that
states two uses of a part, places both, and has one more line that counts
two of it (a list of parts) uses it four times by that sum, and refuses
`UsesUnplaced`. No exporter is known to write a list of parts so. If one
does, the counted line restates the uses beside it where their number is its
quantity.
