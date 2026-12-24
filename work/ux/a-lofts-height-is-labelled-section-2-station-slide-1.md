---
id: a-lofts-height-is-labelled-section-2-station-slide-1
kind: issue
title: a loft's height is a row called "section 2 station slide 1", beside "v degree … structural"
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/small-ends
closed: 2026-12-23
pr: 10098
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

A new loft's one size that matters, the distance between its two
sections, is a Properties row labelled "section 2 station slide 1". The row
above it is "v degree", marked "structural". A person looking for the height
has to try the row to learn that it is the one.

Reproduce: `New profile` with a rectangle, `New profile` with a circle split
into 4 arcs, `Loft tool…` on the two, `Commit loft`, `dump`.

## Where it comes from

`crates/editor-core/src/node.rs` (near :788), the station's slot name
("section {} station slide {}").

## Why P3

There are few rows, and the value is found on the first try.

## Closed (2026-12-23)

PR 10098. The row is called `height`, or `section 3 height` where there are more sections.
