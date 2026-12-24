---
id: a-hovered-datum-is-not-lit
kind: issue
title: A datum under the cursor wears no hover mark
status: closed
opened: 2026-12-13
priority: P3
refs: [8981]
branch: ux/easy-picks
closed: 2026-12-24
pr: 10254
---


Found in the fix pass on PR 8981 (ux/viewport), adding a test that the
selection marks size a datum by the view.

**What happens.** `PickIndex::hovered_for` answers `Hovered::Datum` for
a cursor over a datum's square (`crates/viewer/src/pickindex.rs:2313`,
the `Near::Datum` arm). The hover lane of `marks::edge_overlay`
(`crates/viewer/src/marks.rs:857`) reads only `Hovered::profile`
(`crates/viewer/src/marks.rs:880`), which answers `None` for a datum
(`crates/viewer/src/session/select.rs:350`), and nothing in
`crates/viewer/src` calls `Hovered::datum`. So a hovered datum lights
nothing, where a hovered profile's outline is lit. A selected datum is
lit, through `Selection::Node`.

**Done when** a test hovers a datum and sees its square in
`edge_overlay`'s hovered lane, sized as the selected lane sizes it.

## Closed (2026-12-24)

PR 10254. A datum under the cursor is lit at the size that it is drawn and picked at.
