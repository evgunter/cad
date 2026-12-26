---
id: main-red-torus-near-misses-run-out-of-search-cells-at-the-default-eps
kind: issue
title: Main red (slow set): torus_touch_off_faces' near_misses_answer_by_the_closed_form_distance runs out of the section search's cells at the default eps
status: closed
opened: 2026-12-25
priority: P2
cost: E
closed: 2026-12-25
---


`sweep`'s `torus_touch_off_faces::near_misses_answer_by_the_closed_form_distance`
fails at ε 1e-9 at `crates/sweep/tests/torus_touch_off_faces.rs:559`:

> whole ball, δ = -1.0000000000000001e-7 Union A·B: got GermSectionUnbuilt {
> a_kind: Torus, b_kind: Sphere, why: Refused(Spent(RanOut { allowed: Allowed {
> cap: Cap { of: Counted { name: "section_search_cells", .. }, size: 200000 },
> factor: None }, spent: 200000 })) }

The ball is `100ε` into the donut. The search for the section of the two uses
all of its 200,000 cells.

Found by ATREST's `atrest/corner-in-a-touchs-arc` lane (PR 10814), whose slow
rows it was among. It fails with the same text on main `1b4a15c672` and
`0c655141f8`, and on that PR's heads `029e32609d` and `673b9dbd67`, so it is not
that PR's. When it turned red was not bisected.

The rows that held this test before are closed, and were of another failure, a
union built across a crossing at δ = −1e-4
(`main-red-torus-near-misses-build-the-whole-balls-union-across-a-crossing-at-1e-6.md`).

**Done when** the pose answers as the row asks, or the row holds this refusal
with the reason that it is right.

## Closed (2026-12-25): bisected, and held on its owner's row

PR 10833 (`bd226976fc2`) moved this refusal (bisected locally from `b5f71c32d3`: green at `bb9e448c2a8`, red at `bd226976fc2`). The fix is SCALAR's, on `scalar/the-torus-near-misses-whole-ball-runs-out-of-section-cells-since-pr-10833` (P2), and the row is pinned red at the default and least ε at main's reading (GREEN, lane A).
