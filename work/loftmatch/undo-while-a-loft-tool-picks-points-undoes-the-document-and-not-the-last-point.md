---
id: undo-while-a-loft-tool-picks-points-undoes-the-document-and-not-the-last-point
kind: issue
title: undo while the loft tool picks points undoes the document, and not the last point
status: open
opened: 2026-12-25
priority: P2
---

## Finding

Found by the review of PR 11021, in the running app. With four struts picked
in the loft tool (`Match points`), Undo took the circle out of Profile 3,
which was the last edit of the document. All four rows then read "a step that
Profile 3 no longer has". The struts picked are kept.

The struts are the tool's draft (`MatchDraft`, `crates/viewer/src/loftmatch.rs`)
and not the document's, so the undo key goes past them. A person who has just
clicked a wrong corner presses undo for that click, and loses part of a
profile that may not be in view.

## What closing it takes

While the loft tool is picking points and has one, undo takes back the last
change of the draft (a point picked or moved, a strut removed), and redo gives
it back. With none left it goes to the document, as now. Look first at how the
other tools and the path editor treat undo while they hold a draft, so that
the rule is one rule.
