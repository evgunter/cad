---
id: a-stand-in-caption-is-drawn-over-a-failure-callout
kind: issue
title: a stand-in's caption is drawn over a failure callout near the viewport's foot, because neither is placed knowing of the other
status: open
opened: 2026-12-23
priority: P2
cost: E
---

## Finding

Found by the `ux/still-callouts` lane in a picture taken for PR 9837,
which does not change it. `stand_in_captions`
(`crates/viewer/src/pane/viewport.rs:2446`) draws each caption at the
middle of the viewport's foot, 64 points up. `failure_callouts` places
the callouts without knowing of it (`place_callouts` keeps clear of
other callouts, the overflow line and the anchors), so a callout near the
foot and a caption are drawn over one another.

**To see it**: the starting plate with three fillets of 10 m, one on each
of three of the extrude's lateral edges, and three extrudes of no length,
in a 1280×700 window (`examples/drive.rs`, scale 1). "showing Extrude in
place of Fillet" stands from about (320, 607) to (525, 635), and the
lowest fillet's callout from about (430, 500) to (819, 612), so the
caption covers the callout's bottom edge for 95 points. The overlap here
is 5 points and hides no words; nothing limits it to that.

## Fix

Give the caption one place, under what it captions, clear of the callouts
and the overflow line, or do not draw it: the rule PR 9818 brings in for
the caption of a space that is not the world
(`crates/viewer/src/pane/captions.rs` there, which draws none where no
place is clear). Its width is
`a-stand-in-caption-keeps-the-width-it-was-last-drawn-at`; the two are
one change.
