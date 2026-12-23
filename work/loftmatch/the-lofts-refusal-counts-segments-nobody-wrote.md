---
id: the-lofts-refusal-counts-segments-nobody-wrote
kind: issue
title: a loft that cannot match its sections says section 0 and section 1 have so many segments, which are names and counts the author never wrote
status: closed
opened: 2026-12-22
priority: P1
cost: E
refs: [a-loft-between-a-rectangle-and-a-circle-refuses]
closed: 2026-12-23
pr: 9820
branch: ux/loft-refusal
---


From the drive on `a-loft-between-a-rectangle-and-a-circle-refuses`. The
refusal reads "section 1 has 2 segments and section 0 has 4, but sections
are matched by index. Recourse: supply sections with the same shape"
(`check_shapes`, `crates/sweep/src/skin.rs`).

- The pane calls them `section 1: "Profile 1"` and `section 2:
  "Profile 2"`, so the kernel's 0 and 1 are off by one from what the
  author sees.
- "Segments" is a count the author never wrote. A circle is two arcs
  only because of how it lowers.
- The recourse is a trap. Writing the circle as four arcs pairs the
  rectangle's lower-left corner with the circle's +x point and builds a
  body twisted by 135°, which nothing refuses.

## Owed

One failure value (GUI-DESIGN G6) that names the two profiles as the
pane does, says that the loft joins them vertex by vertex and that their
counts differ, and gives no recourse that builds a twisted body. It
lands ahead of the match, and the match's own refusals replace it.
