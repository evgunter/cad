---
id: two-notches-whose-tips-cross-in-a-top-refuse-in-some-orders
kind: issue
title: An intersect of a block and two notched ones whose tip lines cross in its top refuses its names as a kernel bug where the block comes last
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## What a user meets

The block `[0,8] × [0,6] × [0,2]` intersected with two blocks that each have a V notch
from below, their tips in the block's top and crossing at (3, 3, 2). Where the block
comes last the names refuse: "a copy of a corner held as several meets no recorded
discard between them", which reads as a kernel bug.

Found by the review of PR 11356, in 8 of the orders that it drew. Main refused these
too, with another message of that kind.

## Why

Not traced. It may share the cause of
`a-third-member-that-cuts-a-notchs-tip-names-it-by-the-order`: there as here the last
step meets a corner that a step before it made. If one cure takes both, close both.

## Done when

Every order names, with one table, or refuses in words that say what the user can do.
