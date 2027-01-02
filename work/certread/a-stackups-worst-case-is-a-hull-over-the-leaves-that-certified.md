---
id: a-stackups-worst-case-is-a-hull-over-the-leaves-that-certified
kind: issue
title: May a hull over the leaves that certified be called the worst case, when a larger cap widens it?
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## The question

`worst_case` (`crates/editor-core/src/stackup.rs`) is the hull of the measure over
the leaves that the box drive certified. A drive with a larger cap certifies more
of the box, so the hull can only widen. By `docs/DESIGN.md` `[failure]` ("A cap
decides whether there is an answer, never which") more work may turn a refusal
into an answer or narrow an enclosure, and this is neither. **May a hull over
part of the box be called the worst case?** If not, the choices seen are to
refuse while any mass is unresolved, or to name the number for the part that it
covers.

## What the report says today

- The line is "CERTIFIED WORST CASE (the only gating number): [lo, hi] over N
  certified leaf/leaves". It does not say that the leaves are not the whole box.
- The coverage below it gives the certified mass, the refused mass by class, the
  tail and the unresolved mass.
- With no certified leaf the stackup refuses.

So every number is true of what it names, and a reader who gates on the first
line alone is not told there that part of the box is missing.

Read in the code; no document was run at two caps.

## Why P2

The number is the one that gates, and the report states what it leaves out.
