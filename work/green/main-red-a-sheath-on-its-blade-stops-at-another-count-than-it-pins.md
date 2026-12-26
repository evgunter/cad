---
id: main-red-a-sheath-on-its-blade-stops-at-another-count-than-it-pins
kind: issue
title: main red: a sheath grafted on its blade stops at another count of on-row checks than it pins
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11298
---

`sweep` `a_sheath_grafted_on_its_blade::a_sheath_on_its_blade_stops_where_its_walls_touch_on_the_rim`
(slow set) pins where it stops: "each arc rim's on-row checks are read once",
left 56, right 52 (`crates/sweep/tests/a_sheath_grafted_on_its_blade.rs:110`,
`:159`). It stops on the same assertion at another left count.

- Main at `0a50815d4e9`, least ε (1.37e-12): left 48, by `probe.yml` run
  51808734005.
- PR 11088's branch with that main merged: 48 at the least ε, 40 at the
  default 1e-9.

Not bisected. The right count, 52, has not moved, so some change made the
checks fewer than one for each arc rim's expected read, or the expected count
is itself out of date. Which one is the first question.

**Done when** the change that moved the count is named, and the pin holds or
is replaced with what the new count means.

## Closed

PR 10503 moved the count (merge `a2fb4141477`). Sixteen checks that the interior-loop guard makes left the record, and they are still made. At the least ε eight of them stay on it, beside margins in band, which is the 48. The row no longer pins that count. The trace is in `work/embedsmooth/a-lofts-shared-row-junctions-read-an-arc-rims-iso-checks-again-since-pr-9677.md`.
