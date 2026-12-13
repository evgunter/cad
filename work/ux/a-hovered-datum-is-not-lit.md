---
id: a-hovered-datum-is-not-lit
kind: issue
title: A datum under the cursor wears no hover mark
status: open
opened: 2026-12-13
priority: P3
refs: [8981]
---


Found in the fix pass on PR 8981 (ux/viewport), adding a test that the
selection marks size a datum by the view.

**What happens.** `PickIndex::hovered_for` answers `Hovered::Datum` for a
cursor over a datum's square (`crates/viewer/src/pickindex.rs`, the
`Near::Datum` arm). The hover lane of `marks::edge_overlay` reads only
`Hovered::profile`, which answers `None` for a datum
(`crates/viewer/src/session/select.rs`, `Hovered::profile`), and nothing
in `crates/viewer/src` calls `Hovered::datum`. So a hovered datum lights
nothing, where a hovered profile's outline is lit. A selected datum is
lit, through `Selection::Node`.

**Done when** a test hovers a datum and sees its square in
`edge_overlay`'s hovered lane, sized as the selected lane sizes it.
