---
id: two-doors-cut-a-spans-channels-together-and-two-walks-read-a-range-span-by-span
kind: issue
title: SpanRow is SpanChannels with one channel, two doors cut channels together with no word on which to use, and a range is walked span by span in two places
status: open
opened: 2026-12-29
priority: P3
cost: M
---

## Finding

From the review of PR 12112 (EMBEDGATE, 2026-12-29). None is a fault; each is a
second spelling that a reader has to tell from the first.

- **`SpanRow` is nearly `SpanChannels` with `N = 1`**
  (`crates/geom-core/src/spline/blossom.rs`). Both hold rows of a span's length
  beside the span, minted by a door of `Span`, and `restrict` is one body for
  both. `SpanRow` alone has `blossom` and the derivative by itself,
  `SpanChannels` alone the cut with its derivative.
- **Two doors cut several channels together**: `Span::bernstein_rows`
  (crate-private; `f64` ends, and a wrong length or an end off the span comes
  back as refused coefficients, which `restrictions` counts) and
  `SpanChannels::restrict` (public; `Interval` ends, a wrong length is `None`
  and an end off the span an error, not counted). Neither says when to take
  the other.
- **Two walks read a range span by span** (`crates/geom/src/curves/nurbs.rs`):
  `NurbsCurve3::over_spans` and `SpanDers::over`, each clipping the range to
  each knot span it meets and hulling what it reads there. The second keeps
  each span's nets and reads three orders; the first keeps whole spans'
  answers.

## What would close it

One type for a span's rows and one public door, with its refusals stated; and
one walk that both readers of a range hand their reading to.
`a-spline-window-restriction-has-four-spellings` asks the same one level out.
