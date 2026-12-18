---
id: is-one-value-per-line-at-rest-needed-by-any-reader
kind: issue
title: Is one value per boundary line at rest needed by any reader? (one meridian stored as two values three ulps apart)
status: open
opened: 2026-12-18
priority: P3
cost: E
design: true
refs: [9588, 7991]
parent: the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps
---


The corner fork behind PR 9588 found one geometric line stored as two values. On the notched half donut (`T − P`), a torus meridian is held at `1.5707963267948966` beside a line at `1.5707963267948972`, three ulps apart.

Under PR 9588's three-way reading the body embeds anyway. PR 7991's run rule already reads a run of rows on one line as one enclosure: at `Interval` that meridian is held as `[…8957, …8974]`. So the chart does not need one value per line.

## The question

Does any reader need one value per boundary line at rest?

## Constraints

- If this is ever built, it is built at the mint: a run's line is placed once.
- It is never built as a refusal. A tier-3 refusal of adjacent rows of one line whose values differ would refuse the notched half donut itself, a notch cut on a meridian, which is natural geometry. Ev's PR 8299 condition would send such a refusal to Ev.

## Unchecked

Neither designer traced whether `…8972` comes from a separate mint of the same line. If it does not, "one value per line at rest" is the wrong fix in any case.
