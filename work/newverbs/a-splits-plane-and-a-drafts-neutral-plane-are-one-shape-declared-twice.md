---
id: a-splits-plane-and-a-drafts-neutral-plane-are-one-shape-declared-twice
kind: issue
title: A split's plane and a draft's neutral plane are one shape declared twice
status: open
opened: 2026-12-24
priority: P3
cost: E
---

`topo::SplitPlane` (`crates/topo/src/splitting/mod.rs`) and
`topo::NeutralPlane` (`crates/topo/src/draft.rs`) are each a point and a
unit normal, public, with the same field names. DR4 of
`docs/DRAFT-DESIGN.md` says that the one is as the other is. Whoever gives
a plane to either door from a document or from Python converts it twice.

One type for a plane that is given and is no surface of the body would do
for both. The side that a split calls **Above** is a meaning that the
split adds, and a draft reads the same whichever way the normal points.
The document node (`a-document-and-python-draft-a-parts-walls`) is the
first caller to hold both.
