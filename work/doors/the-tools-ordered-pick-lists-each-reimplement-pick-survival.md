---
id: the-tools-ordered-pick-lists-each-reimplement-pick-survival
kind: issue
title: The tools' ordered pick lists (boolean members, loft sections, part tool) each re-implement pick survival and respeak beside Seats
status: open
opened: 2026-12-04
priority: P3
cost: M
refs: [the-clearance-tool-copies-the-seat-machinery]
---

Found by the review of PR 8225 (the loft tool), finding S1. `LoftTool` (`crates/viewer/src/combine.rs`) holds an appended ordered list of picks. Its `reconcile` copies the boolean tool's member-list `partition(doc.node(..).is_some())`, and it carries the same respeak and the same `section i` / `member i` panel line. The reviewer counts five or more copies of pick survival: `Seats`, the boolean's members, the boolean tools, the loft, and the part tool. The clearance tool's copy is filed separately (`the-clearance-tool-copies-the-seat-machinery`). The copies have already drifted: the loft does not read a viewport pick as the drawn body or port it hit (`seat_read`, `Port`), where the boolean's list does.

The fix is one ordered-list holder beside `Seats`, owning survival, respeak and the panel line, read by every tool that holds a list. Banded with its sibling at P3.
