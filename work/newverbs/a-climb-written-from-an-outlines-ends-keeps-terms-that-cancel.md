---
id: a-climb-written-from-an-outlines-ends-keeps-terms-that-cancel
kind: issue
title: A climb written from an outline's ends keeps terms that cancel
status: open
opened: 2027-01-02
priority: P3
cost: E
---

A rod's climb is the difference of its outline's two ends as they are
written (`crates/viewer/src/climb.rs`, `less`), and only a start that is a
whole term of the end is taken out. So an outline that falls from nothing
to `-p` gives `0 mm - -p` a turn, and one from `a` to `a - p` gives
`a - (a - p)`. The value is right, and the formula follows its variables,
but it reads badly in the hover and in the row.

P3: the number is right.
