---
id: a-flag-mates-slide-recourse-spells-the-builders-call
kind: issue
title: a flag mate's slide recourse spells the builder's call, Coord.slide(), on every door
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

(SMOOTH, from the sweep of `path-recourses-spell-the-builders-methods`.) The
refusal of a slide along a target axis on a flag mate
(`NoChartWhy::NoCarriedAxis`, the `Display` in
`crates/editor-core/src/mate.rs`) says: "write that one slide with no axis
(`Coord.slide()`)". A person who edits the mate in the viewer reads that
sentence too, and writes no call.

The path refusals had the same fault, and say the act and then the name that
every door shares ("continue smoothly (`tangent`)";
`crates/profile/src/path/words.rs`, "A step in a sentence"). Here "write that
one slide with no axis" is already the act, so dropping the parenthesis may be
the whole fix. No other call was found in that file's sentences; what was
searched is string literals that hold a dotted call.
