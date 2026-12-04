---
id: two-placement-editor-doors-drop-its-refusal-silently
kind: issue
title: Two doors that open the placement editor drop MateTool::edit's refusal without a word
status: open
opened: 2026-12-04
priority: P3
---


## Finding

The doors that open the placement editor on a placement call
`MateTool::edit` (or `MateTool::edit_striking`) and, on `Err`, should
say why: `Tools::open_mate_or_news` (`crates/viewer/src/tools.rs`)
opens the editor on `Ok` and answers the news
(`frame::tool_news(&ToolKind::Mate.refuses(&error))`) on `Err`. Two
doors are spelled apart from it and say nothing when the editor does
not open:

- `Tools::hold_target` (`crates/viewer/src/tools.rs`): `let Ok(mut tool)
  = MateTool::edit(doc, placement) else { return false; }`. Its one
  production caller, `Drafts::take_heard` (`crates/viewer/src/drafts.rs`,
  the `Heard::HoldTarget` arm), discards the `bool`, so a held target
  change whose placement the editor refuses vanishes with no line on
  screen.
- `Tools::datum_made` (`crates/viewer/src/tools.rs`, the
  `SessionOp::AddDatum` follow-up): `if let Ok(mut tool) =
  MateTool::edit(doc, datum) { ... }`. The datum just landed, so a
  refusal here is a bug rather than a person's mistake, and it is
  swallowed rather than surfaced.

Found by the fix pass on PR 8181 (`chrome/place-one-line`), which
folded the two sites that already spelled the open-or-refuse match
(`pane::properties` `placement_editing_ui`, `Drafts::take_lead`'s
`Lead::EditPlacement` arm) into `Tools::open_mate_or_news`. These two
were left: making them speak means threading a notices sink through
`take_heard`'s callers (`pane/profile.rs`, `app.rs`) and `Tools::datum_made`,
which is outside that unit.

## Fix

Route both through `Tools::open_mate_or_news` and push its news
where the caller already pushes notices; or, for the `AddDatum`
follow-up, fail loud (the datum was just made a placement, so the
editor refusing it is a broken invariant).
