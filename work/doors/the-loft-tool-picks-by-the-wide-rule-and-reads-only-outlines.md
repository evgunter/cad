---
id: the-loft-tool-picks-by-the-wide-rule-and-reads-only-outlines
kind: issue
title: viewer: the loft tool lights faces and edges it does not take, where OutlinesOnly is what it reads
status: open
opened: 2026-12-24
priority: P4
cost: E
---


Found by the review of PR 10516. `ToolKind::Loft` picks by `PickKinds::Any`
(`ToolKind::pick_kinds`, `crates/viewer/src/tools.rs`), so with the loft
tool open a face or an edge lights under the cursor and wins a click that
seats nothing. Its sections are profiles, picked by their outlines, which
is `PickKinds::OutlinesOnly`, the rule that PR added for the sweep tool.
Change the one arm, and pin that the loft tool's cursor passes a body by.
