---
id: an-edited-profile-in-a-moved-space-is-previewed-where-it-stood
kind: issue
title: viewer: a profile's edit preview ignores its hide (drawn and picked while its toggle or its space is off)
status: open
opened: 2026-11-25
priority: P3
cost: E
---

Found building `vgeom/profile-display` (the rows `a-profile-has-no-display-toggle` and `a-profile-has-no-free-move`).

A committed outline in a free-moved space is drawn and picked under that space's display frame (`display::DisplayView::outline`, read by `pane::viewport::push_committed` and `pickindex::PickIndex::drawn_outlines`). While the edit door holds that profile, the committed lane leaves it out and the preview lane draws the edit's preview instead (`pane::viewport::push_previews`, from `sketch::ProfilePreview::plane`), and the pick measures the preview's outline (`display::PreviewedProfile::outline`, built in `PreviewedProfile::of`). Neither reads the display frame. So opening the edit of a moved profile makes its outline jump back to where its space stands unmoved, and it is drawn and picked there (the two agree, so nothing is picked where nothing is drawn) until the edit closes.

What it should do: the preview of a node in a moved space is drawn and picked under the same frame, through `DisplayView::outline` with the node's space. `PreviewedProfile::of` is handed the node only, so the space has to be read beside it (`Doc::node_space`), and the preview lane needs the display view it is not handed today.

**The hide half.** The same two paths ignore the outline's hide. A profile whose toggle is off, or whose space is hidden, and that is opened in the edit door is drawn by `push_previews` and picked through `PickIndex::drawn_outlines`'s `previewed_profile` arm, which returns the preview's outline before `DisplayView::outline` is asked (found by the review of PR 7771). Whether an edit preview of a hidden profile should be drawn at all is the open half: the edit door may be a reason to show it while it is edited. Either way the draw and the pick should answer it the same way, through `DisplayView::outline`.

Done when: a profile in a free-moved space opened in the edit door is drawn and picked under the space's frame, and a hidden one opened there is drawn and picked as the row's decision says, both read by one test over the lane and the cursor walk.

## 2026-11-30: the frame half is fixed (`vgeom/free-profile-frame`)

The edit preview is now drawn on the plane the outline's own display map carries the profile's plane to (`app.rs`, `sketch::carried_plane` of `DisplayView::outline_map` at `sketch::edited_frame`): the same map the committed drawing is drawn and picked by, for a profile in a moved space and for a free profile's own frame. The pick measures the preview's outline, built from the same plane (`PreviewedProfile::of`), so the two agree. What is left is the hide half above: an edited hidden profile is still drawn and picked by its preview, which is the open question this row asks.

